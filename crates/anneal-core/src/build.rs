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
//! the app's page runs it and hands the result here. A component is compiled
//! here by `oxc`: types are removed and JSX becomes calls.
//!
//! The second step is the same for both and happens only here. Every import
//! in a compiled module is resolved with the rules in [`crate::files`], the
//! rules the validator uses, and rewritten to an address that whatever loads
//! the module can follow. The page never resolves a path.
//!
//! Nothing here runs course code.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use oxc::allocator::Allocator;
use oxc::codegen::Codegen;
use oxc::parser::Parser;
use oxc::semantic::SemanticBuilder;
use oxc::span::SourceType;
use oxc::transformer::{TransformOptions, Transformer};

use crate::error::{Error, err};
use crate::files::{clean, import_target, resolve};
use crate::parse::{QUESTION_FILE, TOPIC_FILE, split_header};
use crate::validate::{CourseBody, bodies};

/// The modules the app provides. Compiled JSX imports the third.
pub const APP_MODULES: [&str; 3] = ["anneal", "react", "react/jsx-runtime"];

/// What a course file is, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// A lesson, a prompt, or a snippet.
    Mdx,
    /// A component or a helper: `.tsx`, `.ts`, `.jsx`, `.js`.
    Script,
    /// An image or a sound, with its media type.
    Media(&'static str),
}

pub fn kind_of(path: &str) -> Option<FileKind> {
    let extension = path.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match extension.as_str() {
        "mdx" => FileKind::Mdx,
        "tsx" | "ts" | "jsx" | "js" => FileKind::Script,
        "png" => FileKind::Media("image/png"),
        "jpg" | "jpeg" => FileKind::Media("image/jpeg"),
        "gif" => FileKind::Media("image/gif"),
        "webp" => FileKind::Media("image/webp"),
        "svg" => FileKind::Media("image/svg+xml"),
        "mp3" => FileKind::Media("audio/mpeg"),
        "wav" => FileKind::Media("audio/wav"),
        "ogg" => FileKind::Media("audio/ogg"),
        "m4a" => FileKind::Media("audio/mp4"),
        "mp4" => FileKind::Media("video/mp4"),
        "webm" => FileKind::Media("video/webm"),
        "mov" => FileKind::Media("video/quicktime"),
        _ => return None,
    })
}

/// How an import is written in the compiled module, so that whatever loads
/// the module can follow it.
pub trait Addresses {
    /// A course file, by its path from the course root, with its extension.
    /// `importer` is the path of the file the import is written in.
    fn course(&self, importer: &str, path: &str, kind: FileKind) -> String;
    /// A module the app provides: one of [`APP_MODULES`].
    fn app(&self, importer: &str, module: &str) -> String;
}

/// Every MDX file of a course that has to be compiled: each lesson and
/// prompt, and each snippet. A snippet is any other `.mdx` file in the
/// course. The header of each is already removed.
pub fn mdx_sources(root: &Path) -> Result<Vec<CourseBody>, Error> {
    let mut sources = bodies(root)?;
    let known: BTreeSet<String> = sources.iter().map(|body| body.path.clone()).collect();
    let mut found = Vec::new();
    walk(root, "", &mut found)?;
    for path in found {
        let name = path.rsplit('/').next().unwrap_or(&path);
        // A topic or question file that is not in the course is a draft.
        if known.contains(&path) || name == TOPIC_FILE || name == QUESTION_FILE {
            continue;
        }
        let text = fs::read_to_string(root.join(&path))
            .map_err(|error| err(format!("`{path}` could not be read: {error}")))?;
        let (_, body) = split_header(&text)?;
        sources.push(CourseBody {
            path,
            source: body.to_string(),
        });
    }
    sources.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(sources)
}

fn walk(root: &Path, dir: &str, found: &mut Vec<String>) -> Result<(), Error> {
    let here = if dir.is_empty() { root.to_path_buf() } else { root.join(dir) };
    for entry in fs::read_dir(&here).map_err(|error| err(error.to_string()))? {
        let path = entry.map_err(|error| err(error.to_string()))?.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let relative = if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") };
        if path.is_dir() {
            walk(root, &relative, found)?;
        } else if name.ends_with(".mdx") {
            found.push(relative);
        }
    }
    Ok(())
}

/// A module, and the course files it imports.
#[derive(Debug, Clone)]
pub struct Module {
    pub code: String,
    /// Course paths, with extensions, in the order they are imported.
    pub imports: Vec<String>,
}

/// Link MDX that the page has compiled. `path` is the `.mdx` file it came
/// from, and `script` is the JavaScript the MDX compiler produced.
pub fn link_mdx(root: &Path, path: &str, script: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    link(root, path, script, addresses)
}

/// Compile and link one component: a `.tsx`, `.ts`, `.jsx`, or `.js` file.
pub fn compile_script(root: &Path, path: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    if kind_of(path) != Some(FileKind::Script) {
        return Err(err(format!("`{path}` is not a component")));
    }
    let source = fs::read_to_string(root.join(path))
        .map_err(|error| err(format!("`{path}` could not be read: {error}")))?;
    let script = component_to_script(path, &source)?;
    link(root, path, &script, addresses)
}

/// Remove types and turn JSX into calls. The output is the same module in
/// plain JavaScript.
fn component_to_script(path: &str, source: &str) -> Result<String, Error> {
    let allocator = Allocator::default();
    let source_type = SourceType::from_path(Path::new(path))
        .map_err(|_| err(format!("`{path}` is not a script")))?;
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
/// loaded. An import that does not resolve is an error that names it.
fn link(root: &Path, path: &str, script: &str, addresses: &dyn Addresses) -> Result<Module, Error> {
    let dir = path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, script, SourceType::mjs()).parse();
    if let Some(problem) = parsed.diagnostics.first() {
        return Err(err(describe(problem, script)));
    }
    // The parser lists every `import` and every `export ... from`. Each is
    // found again in its own statement, as the quoted text to replace.
    let mut sources = Vec::new();
    for (specifier, requests) in &parsed.module_record.requested_modules {
        let specifier = specifier.to_string();
        for request in requests {
            let from = request.statement_span.start as usize;
            let statement = &script[from..request.statement_span.end as usize];
            let quoted = [format!("\"{specifier}\""), format!("'{specifier}'")]
                .into_iter()
                .find_map(|quoted| statement.rfind(&quoted).map(|at| (from + at, quoted.len())));
            let Some((start, length)) = quoted else {
                return Err(err(format!("import `{specifier}` could not be rewritten")));
            };
            sources.push((start, start + length, specifier.clone()));
        }
    }
    sources.sort();
    let mut linked = script.to_string();
    let mut imports = Vec::new();
    // From the end, so the earlier positions stay where they were.
    for (start, end, specifier) in sources.into_iter().rev() {
        let address = if APP_MODULES.contains(&specifier.as_str()) {
            addresses.app(path, &specifier)
        } else {
            let target = import_target(dir, &specifier)
                .map_err(err)?
                .and_then(|target| clean(&target))
                .ok_or_else(|| err(format!("import `{specifier}` cannot be followed")))?;
            let found = resolve(root, &target).ok_or_else(|| {
                err(format!("import `{specifier}` is missing: no file at `{target}`"))
            })?;
            let kind = kind_of(&found).ok_or_else(|| {
                err(format!("`{found}` is not a kind of file a course can import"))
            })?;
            let address = addresses.course(path, &found, kind);
            imports.push(found);
            address
        };
        linked.replace_range(start..end, &format!("{address:?}"));
    }
    imports.reverse();
    Ok(Module {
        code: linked,
        imports,
    })
}

/// A parser or transformer problem, with the line it is on.
fn describe(problem: &oxc::diagnostics::OxcDiagnostic, source: &str) -> String {
    let line = problem
        .labels
        .first()
        .map(|label| source[..(label.offset() as usize).min(source.len())].lines().count().max(1));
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
        let module = link_mdx(&equations(), "topics/01-foundations/02-equality/topic.mdx", script, &Marked).unwrap();
        assert!(module.code.contains("from \"course:topics/01-foundations/02-equality/Balance.tsx\""), "{}", module.code);
        assert!(module.code.contains("from \"course:snippets/both-sides.mdx\""), "{}", module.code);
        assert!(module.code.contains("from \"app:react/jsx-runtime\""), "{}", module.code);
        assert_eq!(
            module.imports,
            vec!["topics/01-foundations/02-equality/Balance.tsx", "snippets/both-sides.mdx"]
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
        assert!(module.code.contains("from \"app:react/jsx-runtime\""), "{}", module.code);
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
        // A header is not part of what gets compiled.
        assert!(sources.iter().all(|body| !body.source.starts_with("+++")));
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
        assert!(bad("import x from \"lodash\"\nexport default x").contains("`lodash` is not something a course can import"));
        assert!(bad("import x from \"./Gone\"\nexport default x").contains("import `./Gone` is missing"));
        assert!(link_mdx(&root, "topics/x/topic.mdx", "import a from \"../../../up\"", &Marked).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
