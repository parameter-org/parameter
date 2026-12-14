//! The builder: turns the files of a course into JavaScript modules.
//!
//! A course is its files as written. A lesson or a prompt is MDX, and a component is
//! TypeScript or JSX. Neither runs as written. Every file becomes one
//! standard module that imports the files it uses. Nothing is bundled: the
//! module that shows a lesson imports its components the way any module
//! imports another, so a component that two lessons use is one module,
//! loaded once.
//!
//! Both kinds are compiled here, in Rust, with one oxc. A lesson or a prompt
//! is compiled by [`compile_mdx`], Sätteri's MDX compiler with Parameter's
//! link rule, and a component by oxc: types are removed and JSX becomes
//! calls.
//!
//! The second step is the same for both and happens only here. Every import
//! in a compiled module is resolved with [`parameter_course::resolve_import`],
//! the rules the course check uses, and rewritten to an address that whatever loads
//! the module can follow. The page never resolves a path.
//!
//! Nothing here runs course code.

mod mdx;

pub use mdx::{compile_mdx, leads_outside};

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::Path;

use oxc::allocator::Allocator;
use oxc::ast::ast::{ImportAttributeKey, ImportExpression, Statement, WithClause};
use oxc::ast_visit::{Visit, walk};
use oxc::codegen::Codegen;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::{SourceType, Span};
use oxc::syntax::module_record::ImportImportName;
use oxc::transformer::{TransformOptions, Transformer};
use parameter_course::{Course, Diagnostic, Error, FileKind, Import, Severity, kind_of, resolve_import};

fn err(message: impl Into<String>) -> Error {
    Error::new(message)
}

/// How an import is written in the compiled module, so that whatever loads
/// the module can follow it.
pub trait Addresses {
    /// A course file, by its path from the course root, with its extension.
    /// `importer` is the path of the file the import is written in.
    fn course(&self, importer: &str, path: &str, kind: FileKind) -> String;
    /// A module the app provides: `parameter`, `react`, or `react/jsx-runtime`.
    fn app(&self, importer: &str, module: &str) -> String;
}

/// One MDX file after the MDX compiler: the file it came from, and the
/// JavaScript the compiler produced.
#[derive(Debug, Clone)]
struct CompiledMdx {
    pub path: String,
    pub code: String,
}

/// A course compiled and linked: what a player shows, and what `parameter
/// check` builds. It is not a format: a course is published as its files.
#[derive(Debug, Default)]
pub struct Built {
    /// Every lesson, prompt, snippet, component, stylesheet, and data file,
    /// as a linked module, by course path.
    pub modules: BTreeMap<String, String>,
    /// The images, sounds, and videos that a module imports.
    pub media: BTreeSet<String>,
    /// What did not build.
    pub failures: Vec<Diagnostic>,
}

/// Where a course's files are: its folder.
#[derive(Clone, Copy)]
struct Source<'a> {
    root: &'a Path,
}

/// Build a course from its compiled MDX. Each compiled file is linked, and
/// every component any of them imports is compiled and linked too, so a
/// course that builds has every module it will ever ask for.
pub fn build_course(course: &Course, addresses: &dyn Addresses) -> Built {
    let mut compiled = Vec::new();
    let mut failures = Vec::new();
    match course.mdx_sources() {
        Ok(bodies) => {
            for body in bodies {
                match compile_mdx(&body.source) {
                    Ok(code) => compiled.push(CompiledMdx { path: body.path, code }),
                    Err(message) => failures.push(Diagnostic {
                        severity: Severity::Error,
                        message,
                        path: Some(body.path),
                    }),
                }
            }
        }
        Err(error) => failures.push(Diagnostic {
            severity: Severity::Error,
            message: error.message,
            path: None,
        }),
    }
    let source = Source { root: &course.root };
    let mut built = build(source, compiled, addresses);
    failures.append(&mut built.failures);
    built.failures = failures;
    built
}

fn build(source: Source<'_>, compiled: Vec<CompiledMdx>, addresses: &dyn Addresses) -> Built {
    let root = source.root;
    let mut built = Built::default();
    let mut failed: BTreeSet<String> = BTreeSet::new();
    // A file to build, and the file that imports it.
    let mut wanted: VecDeque<(String, String)> = VecDeque::new();
    let fail = |built: &mut Built, path: &str, message: String| {
        built.failures.push(Diagnostic {
            severity: Severity::Error,
            message,
            path: Some(path.to_string()),
        });
    };
    for file in compiled {
        match link(source, &file.path, &file.code, addresses) {
            Ok(module) => {
                wanted.extend(module.imports.into_iter().map(|path| (path, file.path.clone())));
                built.modules.insert(file.path, module.code);
            }
            Err(error) => {
                fail(&mut built, &file.path, error.message);
                failed.insert(file.path);
            }
        }
    }
    while let Some((path, importer)) = wanted.pop_front() {
        if built.modules.contains_key(&path) || failed.contains(&path) {
            continue;
        }
        match kind_of(&path) {
            Some(FileKind::Script) => match compile_script(source, &path, addresses) {
                Ok(module) => {
                    wanted.extend(module.imports.into_iter().map(|next| (next, path.clone())));
                    built.modules.insert(path, module.code);
                }
                Err(error) => {
                    fail(&mut built, &path, error.message);
                    failed.insert(path);
                }
            },
            // Every MDX file of the course was compiled before this. One
            // that is not here is a draft, or a file the pass does not list.
            Some(FileKind::Mdx) => {
                fail(
                    &mut built,
                    &importer,
                    format!("it imports `{path}`, which is not part of the course"),
                );
                failed.insert(path);
            }
            Some(FileKind::Media(_)) => {
                built.media.insert(path);
            }
            Some(kind @ (FileKind::Style | FileKind::Data)) => {
                let module = fs::read_to_string(root.join(&path))
                    .map_err(|error| err(format!("`{path}` could not be read: {error}")))
                    .and_then(|text| match kind {
                        FileKind::Style => style_module(&path, &text),
                        _ => data_module(&text),
                    });
                match module {
                    Ok(code) => {
                        built.modules.insert(path, code);
                    }
                    Err(error) => {
                        fail(&mut built, &path, error.message);
                        failed.insert(path);
                    }
                }
            }
            None => {}
        }
    }
    built
}

/// A stylesheet as a module. Importing it puts its rules on the page, once,
/// however many components import it. Where there is no page, it does
/// nothing.
///
/// A stylesheet is on the page and not at its own address, so it cannot name
/// another file: a `url()` to a course file or an `@import` would lead
/// nowhere.
fn style_module(path: &str, css: &str) -> Result<String, Error> {
    use lightningcss::stylesheet::{ParserOptions, StyleSheet};
    use lightningcss::visitor::Visit;
    let mut sheet = StyleSheet::parse(
        css,
        ParserOptions {
            filename: path.to_string(),
            ..ParserOptions::default()
        },
    )
    .map_err(|error| {
        let line = error
            .loc
            .map(|loc| format!(" (line {}, column {})", loc.line + 1, loc.column))
            .unwrap_or_default();
        err(format!("this is not CSS: {}{line}", error.kind))
    })?;
    let mut names = Names::default();
    let _ = sheet.visit(&mut names);
    if let Some(line) = names.imports.first() {
        return Err(err(format!(
            "`@import` cannot be followed. Import the other stylesheet from the component instead (line {line})"
        )));
    }
    for (address, line) in &names.urls {
        let elsewhere = address.starts_with("data:") || address.starts_with('#') || address.contains("://");
        if !elsewhere {
            return Err(err(format!(
                "`url({address})` cannot be followed. A stylesheet cannot name a file of the course. Import the file in the component and set it with the `style` prop (line {line})"
            )));
        }
    }
    let text = js_string(css);
    let path = js_string(path);
    Ok(format!(
        "const css = {text};\nif (typeof document !== \"undefined\") {{\n  const style = document.createElement(\"style\");\n  style.dataset.course = {path};\n  style.textContent = css;\n  document.head.append(style);\n}}\nexport default css;\n"
    ))
}

/// What a stylesheet names outside itself: each `@import`, and each `url()`,
/// with the line it is on, as Lightning CSS reads the sheet. A comment or a
/// string that mentions one names nothing.
#[derive(Default)]
struct Names {
    imports: Vec<u32>,
    urls: Vec<(String, u32)>,
}

impl<'i> lightningcss::visitor::Visitor<'i> for Names {
    type Error = std::convert::Infallible;

    fn visit_types(&self) -> lightningcss::visitor::VisitTypes {
        lightningcss::visit_types!(RULES | URLS)
    }

    fn visit_rule(&mut self, rule: &mut lightningcss::rules::CssRule<'i>) -> Result<(), Self::Error> {
        use lightningcss::visitor::Visit;
        if let lightningcss::rules::CssRule::Import(import) = rule {
            // A rule's line counts from 0, and a `url()`'s from 1.
            self.imports.push(import.loc.line + 1);
        }
        rule.visit_children(self)
    }

    fn visit_url(&mut self, url: &mut lightningcss::values::url::Url<'i>) -> Result<(), Self::Error> {
        self.urls.push((url.url.to_string(), url.loc.line));
        Ok(())
    }
}

/// A JSON file as a module whose default export is the value.
fn data_module(json: &str) -> Result<String, Error> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|error| err(format!("this is not JSON: {error}")))?;
    Ok(format!("export default {value};\n"))
}

/// A module, and the course files it imports.
#[derive(Debug, Clone)]
struct Module {
    code: String,
    /// Course paths, with extensions, in the order they are imported.
    imports: Vec<String>,
}

/// Compile and link one component: a `.tsx`, `.ts`, `.jsx`, or `.js` file.
fn compile_script(source: Source<'_>, path: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    if kind_of(path) != Some(FileKind::Script) {
        return Err(err(format!("`{path}` is not a component")));
    }
    let text = fs::read_to_string(source.root.join(path))
        .map_err(|error| err(format!("`{path}` could not be read: {error}")))?;
    let script = component_to_script(path, &text)?;
    link(source, path, &script, addresses)
}

/// Remove types and turn JSX into calls. The output is the same module in
/// plain JavaScript.
fn component_to_script(path: &str, source: &str) -> Result<String, Error> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(Path::new(path)).map_err(|_| err(format!("`{path}` is not a script")))?;
    let parsed = Parser::new(&allocator, source, source_type).parse();
    if let Some(problem) = parsed.errors.first() {
        return Err(err(describe(problem, source)));
    }
    let mut program = parsed.program;
    let semantic = SemanticBuilder::new().build(&program);
    let scoping = semantic.semantic.into_scoping();
    let transformed = Transformer::new(&allocator, Path::new(path), &TransformOptions::default())
        .build_with_scoping(scoping, &mut program);
    if let Some(problem) = transformed.errors.first() {
        return Err(err(describe(problem, source)));
    }
    Ok(Codegen::new().build(&program).code)
}

/// Link one compiled module: `path` is the course file it came from, and
/// `script` is JavaScript. Every import in it is rewritten to an address
/// that can be loaded: each `import`, each `export ... from`, and each `import()`. An
/// import that does not resolve is an error that names it.
fn link(source: Source<'_>, path: &str, script: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, script, SourceType::mjs()).parse();
    if let Some(problem) = parsed.errors.first() {
        return Err(err(describe(problem, script)));
    }
    // `Choice`, `Option`, and `Input` answer a question, which a tool reads from the
    // question's own file. Anywhere else, their answer could not be read.
    if !is_question(path)
        && let Some(entry) = parsed.module_record.import_entries.iter().find(|entry| {
            entry.module_request.name == "parameter"
                && matches!(&entry.import_name, ImportImportName::Name(name) if parameter_course::ELEMENTS.contains(&name.name.as_str()))
        })
    {
        return Err(err(format!(
            "`{path}` imports `{}` from `parameter`. `Choice`, `Option`, and `Input` are for a question's own file, `{}`, where the answer can be read",
            entry.local_name.name,
            parameter_course::QUESTION_FILE
        )));
    }
    // The parser says where each specifier is written, quotes included.
    let text = |span: Span| &script[span.start as usize..span.end as usize];
    let mut sources: Vec<(Span, String)> = Vec::new();
    for (specifier, requests) in &parsed.module_record.requested_modules {
        for request in requests {
            sources.push((request.span, specifier.to_string()));
        }
    }
    for dynamic in &parsed.module_record.dynamic_imports {
        let written = text(dynamic.module_request);
        let specifier = plain_string(written).ok_or_else(|| {
            err(format!(
                "`import({written})` cannot be followed. Name the file as a plain string, as in `import(\"./Chart.tsx\")`"
            ))
        })?;
        sources.push((dynamic.module_request, specifier.to_string()));
    }
    // Import attributes, `with { type: "json" }`, by where the specifier
    // they belong to starts. A player turns each file into a module of its
    // own, so the one attribute a course may write is removed here.
    let mut attributes: BTreeMap<u32, (u32, &WithClause<'_>)> = BTreeMap::new();
    for statement in &parsed.program.body {
        let (specifier, clause) = match statement {
            Statement::ImportDeclaration(it) => (Some(&it.source), it.with_clause.as_deref()),
            Statement::ExportNamedDeclaration(it) => (it.source.as_ref(), it.with_clause.as_deref()),
            Statement::ExportAllDeclaration(it) => (Some(&it.source), it.with_clause.as_deref()),
            _ => continue,
        };
        if let (Some(specifier), Some(clause)) = (specifier, clause) {
            attributes.insert(specifier.span.start, (specifier.span.end, clause));
        }
    }
    let mut options = ImportOptions(None);
    options.visit_program(&parsed.program);
    if let Some(span) = options.0 {
        return Err(err(format!(
            "`{}` gives `import()` options. An `import()` takes only the file, as in `import(\"./data.json\")`",
            text(span)
        )));
    }
    sources.sort_by_key(|(span, _)| span.start);
    let mut linked = script.to_string();
    let mut imports = Vec::new();
    // From the end, so the earlier positions stay where they were.
    for (span, specifier) in sources.into_iter().rev() {
        let resolved = resolve_import(source.root, path, &specifier).map_err(err)?;
        let kind = match &resolved {
            Import::App(_) => None,
            Import::File(found) => Some(
                kind_of(found).ok_or_else(|| err(format!("`{found}` is not a kind of file a course can import")))?,
            ),
        };
        if let Some((_, clause)) = attributes.get(&span.start) {
            if !(matches!(kind, Some(FileKind::Data)) && is_json_type(clause)) {
                return Err(err(format!(
                    "`{specifier}` is imported `{}`. Only a `.json` file may be imported with attributes, and only `with {{ type: \"json\" }}`",
                    text(clause.span)
                )));
            }
            linked.replace_range(span.end as usize..clause.span.end as usize, "");
        }
        let address = match resolved {
            Import::App(module) => addresses.app(path, &module),
            Import::File(found) => {
                let address = addresses.course(path, &found, kind.unwrap_or(FileKind::Data));
                imports.push(found);
                address
            }
        };
        linked.replace_range(span.start as usize..span.end as usize, &js_string(&address));
    }
    imports.reverse();
    Ok(Module { code: linked, imports })
}

/// Whether an import's attributes are exactly `type: "json"`.
fn is_json_type(clause: &WithClause<'_>) -> bool {
    let [attribute] = clause.with_entries.as_slice() else {
        return false;
    };
    let key = match &attribute.key {
        ImportAttributeKey::Identifier(name) => name.name.as_str(),
        ImportAttributeKey::StringLiteral(name) => name.value.as_str(),
    };
    key == "type" && attribute.value.value == "json"
}

/// The first `import()` given options, such as attributes.
struct ImportOptions(Option<Span>);

impl<'a> Visit<'a> for ImportOptions {
    fn visit_import_expression(&mut self, it: &ImportExpression<'a>) {
        if it.options.is_some() && self.0.is_none() {
            self.0 = Some(it.span);
        }
        walk::walk_import_expression(self, it);
    }
}

/// `text` as a JavaScript string literal, quotes included. A JSON string is
/// one, with every quote, backslash, and control character escaped as
/// JavaScript reads it, which Rust's own `{:?}` does not promise.
pub(crate) fn js_string(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

/// Whether the course file at `path` is a question's own file.
fn is_question(path: &str) -> bool {
    path == parameter_course::QUESTION_FILE || path.ends_with(&format!("/{}", parameter_course::QUESTION_FILE))
}

/// The inside of a string written with one kind of quote and no escape.
fn plain_string(written: &str) -> Option<&str> {
    let quote = written.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let inner = written.strip_prefix(quote)?.strip_suffix(quote)?;
    (!inner.contains(quote) && !inner.contains('\\')).then_some(inner)
}

/// A parser or transformer problem, with the line it is on.
fn describe(problem: &oxc::diagnostics::OxcDiagnostic, source: &str) -> String {
    let line = problem
        .labels
        .as_ref()
        .and_then(|labels| labels.first())
        .map(|label| source[..label.offset().min(source.len())].lines().count().max(1));
    match line {
        Some(line) => format!("{} (line {line})", problem.message),
        None => problem.message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stylesheet_is_read_as_css_and_not_searched_as_text() {
        // A comment or a string that mentions `@import` or `url(` names nothing.
        let fine = "/* not @import \"x.css\"; and not url(pan.svg) */\n.a::before { content: \"url(pan.svg)\"; }\n.b { background: url(https://example.com/a.png) }\n.c { mask: url(#shape); background: url(\"data:image/png;base64,AA==\") }\n";
        assert!(
            style_module("src/a.css", fine).is_ok(),
            "{:?}",
            style_module("src/a.css", fine).err()
        );
        let named = style_module(
            "src/a.css",
            ".a { color: red }\n.b { background: url( \"pan.svg\" ) }\n",
        )
        .unwrap_err();
        assert!(
            named.message.contains("url(pan.svg)") && named.message.contains("line 2"),
            "{}",
            named.message
        );
        let imported = style_module("src/a.css", "\n@import \"other.css\";\n").unwrap_err();
        assert!(
            imported.message.contains("@import") && imported.message.contains("line 2"),
            "{}",
            imported.message
        );
        let broken = style_module("src/a.css", ".a {\n  color: red;\n}\n}\n.b { color: blue }\n").unwrap_err();
        assert!(
            broken.message.contains("not CSS") && broken.message.contains("line 4"),
            "{}",
            broken.message
        );
        // What a module of it says the path is, as JavaScript reads a string.
        let module = style_module("src/\"odd\".css", ".a {}").unwrap();
        assert!(
            module.contains(r#"style.dataset.course = "src/\"odd\".css";"#),
            "{module}"
        );
    }

    #[test]
    fn a_javascript_string_is_written_as_javascript_reads_it() {
        assert_eq!(js_string("a\"b\\c"), r#""a\"b\\c""#);
        // `\0` then a digit is an error in JavaScript, which Rust's `{:?}` would write.
        assert_eq!(js_string("\u{0}1"), r#""\u00001""#);
    }
    use std::path::PathBuf;

    struct Marked;
    impl Addresses for Marked {
        fn course(&self, _importer: &str, path: &str, _kind: FileKind) -> String {
            format!("course:{path}")
        }
        fn app(&self, _importer: &str, module: &str) -> String {
            format!("app:{module}")
        }
    }

    fn equations() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/equations")
    }

    fn at(root: &Path) -> Source<'_> {
        Source { root }
    }

    #[test]
    fn compiled_mdx_is_linked_to_the_files_it_imports() {
        // What the MDX compiler makes of a lesson: imports kept, JSX turned to calls.
        let script = "import {jsx as _jsx} from \"react/jsx-runtime\";\nimport Balance from \"./Balance.tsx\";\nimport BothSides from \"@/snippets/both-sides.mdx\";\nexport default function MDXContent() { return _jsx(Balance, {}); }\n";
        let module = link(
            at(&equations()),
            "src/01-foundations/02-equality/topic.mdx",
            script,
            &Marked,
        )
        .unwrap();
        assert!(
            module
                .code
                .contains("from \"course:src/01-foundations/02-equality/Balance.tsx\""),
            "{}",
            module.code
        );
        assert!(
            module.code.contains("from \"course:src/snippets/both-sides.mdx\""),
            "{}",
            module.code
        );
        assert!(
            module.code.contains("from \"app:react/jsx-runtime\""),
            "{}",
            module.code
        );
        assert_eq!(
            module.imports,
            vec![
                "src/01-foundations/02-equality/Balance.tsx",
                "src/snippets/both-sides.mdx"
            ]
        );
    }

    #[test]
    fn a_component_loses_its_types_and_its_jsx() {
        let module = compile_script(
            at(&equations()),
            "src/01-foundations/02-equality/04-keep-it-level/Pick.tsx",
            &Marked,
        )
        .unwrap();
        assert!(module.code.contains("from \"app:parameter\""), "{}", module.code);
        assert!(
            module.code.contains("from \"app:react/jsx-runtime\""),
            "{}",
            module.code
        );
        assert!(!module.code.contains("string[]"), "{}", module.code);
        assert!(!module.code.contains("<button"), "{}", module.code);
        assert!(module.imports.is_empty());
    }

    #[test]
    fn a_course_is_built_from_its_compiled_mdx() {
        let script = "import Balance from \"./Balance.tsx\";\nimport scale from \"./scale.svg\";\nconst later = () => import('./Balance.tsx');\nexport default function MDXContent() { return null; }\n";
        let lesson = "src/01-foundations/02-equality/topic.mdx";
        let built = build(
            at(&equations()),
            vec![
                CompiledMdx {
                    path: lesson.into(),
                    code: script.into(),
                },
                CompiledMdx {
                    path: "src/snippets/x.mdx".into(),
                    code: "import a from \"./gone.mdx\"".into(),
                },
            ],
            &Marked,
        );
        let component = "src/01-foundations/02-equality/Balance.tsx";
        assert!(built.modules.contains_key(component), "{:?}", built.modules.keys());
        // A dynamic import is linked like any other.
        assert!(
            built.modules[lesson].contains(&format!("import(\"course:{component}\")")),
            "{}",
            built.modules[lesson]
        );
        assert_eq!(
            built.media.iter().collect::<Vec<_>>(),
            vec!["src/01-foundations/02-equality/scale.svg"]
        );
        assert_eq!(built.failures.len(), 1, "{:?}", built.failures);
        assert_eq!(built.failures[0].path.as_deref(), Some("src/snippets/x.mdx"));
        let computed = link(
            at(&equations()),
            lesson,
            "const name = \"./Balance\"; import(name);",
            &Marked,
        );
        assert!(computed.unwrap_err().message.contains("plain string"));
    }

    #[test]
    fn json_may_be_imported_with_its_type_and_nothing_else_with_attributes() {
        let dir = std::env::temp_dir().join(format!("parameter-attributes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/data.json"), "[1]").unwrap();
        fs::write(dir.join("src/look.css"), "p {}").unwrap();
        let linked = |script: &str| link(at(&dir), "src/A.tsx", script, &Marked);
        // The attribute is removed, as the player makes the file a module.
        let module = linked("import data from \"./data.json\" with { type: \"json\" };\nexport { data };").unwrap();
        assert!(
            module.code.starts_with("import data from \"course:src/data.json\";"),
            "{}",
            module.code
        );
        assert!(
            linked("export { default } from './data.json' with { 'type': 'json' };")
                .unwrap()
                .code
                .starts_with("export { default } from \"course:src/data.json\";")
        );
        for wrong in [
            "import \"./look.css\" with { type: \"css\" };",
            "import data from \"./data.json\" with { type: \"text\" };",
            "import React from \"react\" with { type: \"json\" };",
        ] {
            assert!(
                linked(wrong).unwrap_err().message.contains("with attributes"),
                "{wrong}"
            );
        }
        let dynamic = linked("const d = import(\"./data.json\", { with: { type: \"json\" } });");
        assert!(dynamic.unwrap_err().message.contains("takes only the file"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_problem_names_what_is_wrong() {
        let root = equations();
        let dir = std::env::temp_dir().join(format!("parameter-build-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("components")).unwrap();
        let bad = |source: &str| {
            fs::write(dir.join("components/A.tsx"), source).unwrap();
            compile_script(at(&dir), "components/A.tsx", &Marked)
                .unwrap_err()
                .message
        };
        assert!(bad("export default function A() { return <p> }").contains("line 1"));
        assert!(
            bad("import x from \"lodash\"\nexport default x").contains("`lodash` is not something a course can import")
        );
        assert!(bad("import x from \"./Gone\"\nexport default x").contains("import `./Gone` is missing"));
        assert!(link(at(&root), "src/x/topic.mdx", "import a from \"../../../up\"", &Marked).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_stylesheet_and_a_data_file_are_modules() {
        let root = std::env::temp_dir().join(format!("parameter-build-kinds-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src/components")).unwrap();
        fs::write(
            root.join("src/components/Chart.tsx"),
            "import \"./Chart.css\"\nimport points from \"./points.json\"\nexport default function Chart() { return <p className=\"chart\">{points.length}</p> }\n",
        )
        .unwrap();
        fs::write(
            root.join("src/components/Chart.css"),
            ".chart { color: var(--parameter-ink); }\n",
        )
        .unwrap();
        fs::write(root.join("src/components/points.json"), "[1, 2, 3]\n").unwrap();
        let lesson = CompiledMdx {
            path: "src/a/topic.mdx".into(),
            code: "import Chart from \"@/components/Chart.tsx\";\nexport default Chart;\n".into(),
        };
        let built = build(at(&root), vec![lesson.clone()], &Marked);
        assert!(built.failures.is_empty(), "{:?}", built.failures);
        let chart = &built.modules["src/components/Chart.tsx"];
        assert!(chart.contains("\"course:src/components/Chart.css\""), "{chart}");
        assert!(chart.contains("from \"course:src/components/points.json\""), "{chart}");
        let style = &built.modules["src/components/Chart.css"];
        assert!(style.contains(".chart { color: var(--parameter-ink); }"), "{style}");
        assert!(style.contains("document.head.append(style)"), "{style}");
        assert_eq!(built.modules["src/components/points.json"], "export default [1,2,3];\n");

        // A stylesheet cannot name a file, and data has to be JSON.
        fs::write(
            root.join("src/components/Chart.css"),
            ".chart { background: url(grid.png); }\n",
        )
        .unwrap();
        fs::write(root.join("src/components/points.json"), "[1, 2,\n").unwrap();
        let built = build(at(&root), vec![lesson], &Marked);
        let messages: Vec<&str> = built.failures.iter().map(|f| f.message.as_str()).collect();
        assert!(
            messages
                .iter()
                .any(|m| m.contains("`url(grid.png)` cannot be followed")),
            "{messages:?}"
        );
        assert!(messages.iter().any(|m| m.contains("this is not JSON")), "{messages:?}");
        let _ = fs::remove_dir_all(&root);
    }
}
