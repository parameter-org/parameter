//! The builder: turns the files of a course into JavaScript modules.
//!
//! A course is source. A lesson or a prompt is MDX, and a component is
//! TypeScript or JSX. Neither runs as written. Every file becomes one
//! standard module that imports the files it uses. Nothing is bundled: the
//! module that shows a lesson imports its components the way any module
//! imports another, so a component that two lessons use is one module,
//! loaded once.
//!
//! Two compilers do the first step, each the standard one for its language.
//! MDX is compiled by the MDX project's own compiler, which is JavaScript, so
//! whatever runs JavaScript compiles it and hands the result to
//! [`build_course`]. A component is compiled here by `oxc`: types are removed
//! and JSX becomes calls.
//!
//! The second step is the same for both and happens only here. Every import
//! in a compiled module is resolved with the rules in [`crate::files`], the
//! rules the validator uses, and rewritten to an address that whatever loads
//! the module can follow. The page never resolves a path.
//!
//! Nothing here runs course code.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::Path;

use oxc::allocator::Allocator;
use oxc::codegen::Codegen;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::{SourceType, Span};
use oxc::transformer::{TransformOptions, Transformer};
use serde::Deserialize;
use ts_rs::TS;

use crate::error::{Error, err};
use crate::files::{clean, import_target, resolve};
use crate::parse::{APP_MODULES, JSX_RUNTIME};
use crate::validate::{CourseBody, Diagnostic, Severity, bodies};

/// What a course file is, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// A lesson, a prompt, or a snippet.
    Mdx,
    /// A component or a helper: `.tsx`, `.ts`, `.jsx`, `.js`.
    Script,
    /// An image, a sound, or a video, with its media type.
    Media(&'static str),
}

pub fn kind_of(path: &str) -> Option<FileKind> {
    let extension = path.rsplit_once('.')?.1.to_ascii_lowercase();
    match extension.as_str() {
        "mdx" => Some(FileKind::Mdx),
        "tsx" | "ts" | "jsx" | "js" => Some(FileKind::Script),
        _ => {
            let media = mime_guess::from_ext(&extension).first_raw()?;
            ["image/", "audio/", "video/"]
                .iter()
                .any(|family| media.starts_with(family))
                .then_some(FileKind::Media(media))
        }
    }
}

/// How an import is written in the compiled module, so that whatever loads
/// the module can follow it.
pub trait Addresses {
    /// A course file, by its path from the course root, with its extension.
    /// `importer` is the path of the file the import is written in.
    fn course(&self, importer: &str, path: &str, kind: FileKind) -> String;
    /// A module the app provides: `anneal`, `react`, or `react/jsx-runtime`.
    fn app(&self, importer: &str, module: &str) -> String;
}

/// Every MDX file of a course that has to be compiled: each lesson and
/// prompt, and each snippet. A snippet is any other `.mdx` file in the
/// course. Each is the whole file, header included, so that a line number
/// from the MDX compiler is a line of the file.
pub fn mdx_sources(root: &Path) -> Result<Vec<CourseBody>, Error> {
    let mut paths: BTreeSet<String> = bodies(root)?.into_iter().map(|body| body.path).collect();
    let mut found = Vec::new();
    walk(root, "", &mut found)?;
    for path in found {
        // A topic or question file that is not in the course is a draft.
        if !path.ends_with(TOPIC_SUFFIX) && !path.ends_with(QUESTION_SUFFIX) {
            paths.insert(path);
        }
    }
    paths
        .into_iter()
        .map(|path| {
            let source = fs::read_to_string(root.join(&path))
                .map_err(|error| err(format!("`{path}` could not be read: {error}")))?;
            Ok(CourseBody { path, source })
        })
        .collect()
}

const TOPIC_SUFFIX: &str = "/topic.mdx";
const QUESTION_SUFFIX: &str = "/question.mdx";

fn walk(root: &Path, dir: &str, found: &mut Vec<String>) -> Result<(), Error> {
    let here = if dir.is_empty() {
        root.to_path_buf()
    } else {
        root.join(dir)
    };
    for entry in fs::read_dir(&here).map_err(|error| err(error.to_string()))? {
        let path = entry.map_err(|error| err(error.to_string()))?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let relative = if dir.is_empty() {
            name.to_string()
        } else {
            format!("{dir}/{name}")
        };
        if path.is_dir() {
            walk(root, &relative, found)?;
        } else if name.ends_with(".mdx") {
            found.push(relative);
        }
    }
    Ok(())
}

/// One MDX file after the MDX compiler: the file it came from, and the
/// JavaScript the compiler produced.
#[derive(Debug, Clone, Deserialize, TS)]
#[ts(export)]
pub struct CompiledMdx {
    pub path: String,
    pub code: String,
}

/// A built course.
#[derive(Debug, Default)]
pub struct Built {
    /// Every lesson, prompt, snippet, and component, compiled and linked, by
    /// course path.
    pub modules: BTreeMap<String, String>,
    /// The images, sounds, and videos that a module imports.
    pub media: BTreeSet<String>,
    /// What did not build.
    pub failures: Vec<Diagnostic>,
}

/// Build a course from its compiled MDX. Each compiled file is linked, and
/// every component any of them imports is compiled and linked too, so a
/// course that builds has every module it will ever ask for.
pub fn build_course(root: &Path, compiled: Vec<CompiledMdx>, addresses: &dyn Addresses) -> Built {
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
        match link(root, &file.path, &file.code, addresses) {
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
            Some(FileKind::Script) => match compile_script(root, &path, addresses) {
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
            None => {}
        }
    }
    built
}

/// A module, and the course files it imports.
#[derive(Debug, Clone)]
pub struct Module {
    pub code: String,
    /// Course paths, with extensions, in the order they are imported.
    pub imports: Vec<String>,
}

/// Link MDX that has been compiled. `path` is the `.mdx` file it came from,
/// and `script` is the JavaScript the MDX compiler produced.
pub fn link_mdx(root: &Path, path: &str, script: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    link(root, path, script, addresses)
}

/// Compile and link one component: a `.tsx`, `.ts`, `.jsx`, or `.js` file.
pub fn compile_script(root: &Path, path: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    if kind_of(path) != Some(FileKind::Script) {
        return Err(err(format!("`{path}` is not a component")));
    }
    let source =
        fs::read_to_string(root.join(path)).map_err(|error| err(format!("`{path}` could not be read: {error}")))?;
    let script = component_to_script(path, &source)?;
    link(root, path, &script, addresses)
}

/// Remove types and turn JSX into calls. The output is the same module in
/// plain JavaScript.
fn component_to_script(path: &str, source: &str) -> Result<String, Error> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(Path::new(path)).map_err(|_| err(format!("`{path}` is not a script")))?;
    let parsed = Parser::new(&allocator, source, source_type).parse();
    if let Some(problem) = parsed.diagnostics.first() {
        return Err(err(describe(problem, source)));
    }
    let mut program = parsed.program;
    let semantic = SemanticBuilder::new().build(&program);
    let scoping = semantic.semantic.into_scoping();
    let transformed = Transformer::new(&allocator, Path::new(path), &TransformOptions::default())
        .build_with_scoping(scoping, &mut program);
    if let Some(problem) = transformed.diagnostics.first() {
        return Err(err(describe(problem, source)));
    }
    Ok(Codegen::new().build(&program).code)
}

/// Rewrite every import in a compiled module to an address that can be
/// loaded: each `import`, each `export ... from`, and each `import()`. An
/// import that does not resolve is an error that names it.
fn link(root: &Path, path: &str, script: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    let dir = path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, script, SourceType::mjs()).parse();
    if let Some(problem) = parsed.diagnostics.first() {
        return Err(err(describe(problem, script)));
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
                "`import({written})` cannot be followed. Name the file as a plain string, as in `import(\"./Chart\")`"
            ))
        })?;
        sources.push((dynamic.module_request, specifier.to_string()));
    }
    sources.sort_by_key(|(span, _)| span.start);
    let mut linked = script.to_string();
    let mut imports = Vec::new();
    // From the end, so the earlier positions stay where they were.
    for (span, specifier) in sources.into_iter().rev() {
        let address = if APP_MODULES.contains(&specifier.as_str()) || specifier == JSX_RUNTIME {
            addresses.app(path, &specifier)
        } else {
            let target = import_target(dir, &specifier)
                .map_err(err)?
                .and_then(|target| clean(&target))
                .ok_or_else(|| err(format!("import `{specifier}` cannot be followed")))?;
            let found = resolve(root, &target)
                .ok_or_else(|| err(format!("import `{specifier}` is missing: no file at `{target}`")))?;
            let kind =
                kind_of(&found).ok_or_else(|| err(format!("`{found}` is not a kind of file a course can import")))?;
            let address = addresses.course(path, &found, kind);
            imports.push(found);
            address
        };
        linked.replace_range(span.start as usize..span.end as usize, &format!("{address:?}"));
    }
    imports.reverse();
    Ok(Module { code: linked, imports })
}

/// The inside of a string written with one kind of quote and no escape.
fn plain_string(written: &str) -> Option<&str> {
    let quote = written.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let inner = written.strip_prefix(quote)?.strip_suffix(quote)?;
    (!inner.contains(quote) && !inner.contains('\\')).then_some(inner)
}

/// A parser or transformer problem, with the line it is on.
fn describe(problem: &oxc::diagnostics::OxcDiagnostic, source: &str) -> String {
    let line = problem.labels.first().map(|label| {
        source[..(label.offset() as usize).min(source.len())]
            .lines()
            .count()
            .max(1)
    });
    match line {
        Some(line) => format!("{} (line {line})", problem.message),
        None => problem.message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn compiled_mdx_is_linked_to_the_files_it_imports() {
        // What the MDX compiler makes of a lesson: imports kept, JSX turned to calls.
        let script = "import {jsx as _jsx} from \"react/jsx-runtime\";\nimport Balance from \"./Balance\";\nimport BothSides from \"@course/snippets/both-sides.mdx\";\nexport default function MDXContent() { return _jsx(Balance, {}); }\n";
        let module = link_mdx(
            &equations(),
            "topics/01-foundations/02-equality/topic.mdx",
            script,
            &Marked,
        )
        .unwrap();
        assert!(
            module
                .code
                .contains("from \"course:topics/01-foundations/02-equality/Balance.tsx\""),
            "{}",
            module.code
        );
        assert!(
            module.code.contains("from \"course:snippets/both-sides.mdx\""),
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
                "topics/01-foundations/02-equality/Balance.tsx",
                "snippets/both-sides.mdx"
            ]
        );
    }

    #[test]
    fn a_component_loses_its_types_and_its_jsx() {
        let module = compile_script(
            &equations(),
            "topics/01-foundations/02-equality/questions/keep-it-level/Pick.tsx",
            &Marked,
        )
        .unwrap();
        assert!(module.code.contains("from \"app:anneal\""), "{}", module.code);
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
    fn every_mdx_file_in_the_course_is_listed_and_a_draft_is_not() {
        let sources = mdx_sources(&equations()).unwrap();
        let paths: Vec<&str> = sources.iter().map(|body| body.path.as_str()).collect();
        assert!(paths.contains(&"snippets/both-sides.mdx"), "{paths:?}");
        assert!(paths.contains(&"topics/02-solving/01-one-step/topic.mdx"));
        assert!(paths.contains(&"topics/01-foundations/02-equality/questions/keep-it-level/question.mdx"));
        assert!(!paths.iter().any(|path| path.contains("_inequalities")), "{paths:?}");
        // The whole file is compiled, so a line number is a line of the file.
        let lesson = sources
            .iter()
            .find(|body| body.path.ends_with("01-one-step/topic.mdx"))
            .unwrap();
        assert!(lesson.source.starts_with("+++"));
    }

    #[test]
    fn a_course_is_built_from_its_compiled_mdx() {
        let script = "import Balance from \"./Balance\";\nimport scale from \"./scale.svg\";\nconst later = () => import('./Balance');\nexport default function MDXContent() { return null; }\n";
        let lesson = "topics/01-foundations/02-equality/topic.mdx";
        let built = build_course(
            &equations(),
            vec![
                CompiledMdx {
                    path: lesson.into(),
                    code: script.into(),
                },
                CompiledMdx {
                    path: "snippets/x.mdx".into(),
                    code: "import a from \"./gone.mdx\"".into(),
                },
            ],
            &Marked,
        );
        let component = "topics/01-foundations/02-equality/Balance.tsx";
        assert!(built.modules.contains_key(component), "{:?}", built.modules.keys());
        // A dynamic import is linked like any other.
        assert!(
            built.modules[lesson].contains(&format!("import(\"course:{component}\")")),
            "{}",
            built.modules[lesson]
        );
        assert_eq!(
            built.media.iter().collect::<Vec<_>>(),
            vec!["topics/01-foundations/02-equality/scale.svg"]
        );
        assert_eq!(built.failures.len(), 1, "{:?}", built.failures);
        assert_eq!(built.failures[0].path.as_deref(), Some("snippets/x.mdx"));
        let computed = link_mdx(
            &equations(),
            lesson,
            "const name = \"./Balance\"; import(name);",
            &Marked,
        );
        assert!(computed.unwrap_err().message.contains("plain string"));
    }

    #[test]
    fn a_file_is_known_by_its_extension() {
        assert_eq!(kind_of("a/b.MDX"), Some(FileKind::Mdx));
        assert_eq!(kind_of("a/b.ts"), Some(FileKind::Script));
        assert_eq!(kind_of("a/scale.svg"), Some(FileKind::Media("image/svg+xml")));
        assert!(matches!(kind_of("a/note.mp3"), Some(FileKind::Media(media)) if media.starts_with("audio/")));
        assert!(matches!(kind_of("a/clip.mp4"), Some(FileKind::Media("video/mp4"))));
        assert_eq!(kind_of("a/data.json"), None);
        assert_eq!(kind_of("a/plain"), None);
    }

    #[test]
    fn a_problem_names_what_is_wrong() {
        let root = equations();
        let dir = std::env::temp_dir().join(format!("anneal-build-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("components")).unwrap();
        let bad = |source: &str| {
            fs::write(dir.join("components/A.tsx"), source).unwrap();
            compile_script(&dir, "components/A.tsx", &Marked).unwrap_err().message
        };
        assert!(bad("export default function A() { return <p> }").contains("line 1"));
        assert!(
            bad("import x from \"lodash\"\nexport default x").contains("`lodash` is not something a course can import")
        );
        assert!(bad("import x from \"./Gone\"\nexport default x").contains("import `./Gone` is missing"));
        assert!(link_mdx(&root, "topics/x/topic.mdx", "import a from \"../../../up\"", &Marked).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
