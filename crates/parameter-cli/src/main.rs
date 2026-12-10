//! The command an author runs.
//!
//!   parameter check <course>...                 the pass over the folder
//!   parameter mdx <course>                      every MDX file, as JSON
//!   parameter emit <course> <compiled> <out>    every module, as files
//!
//! The last two are the two halves of a build outside the app. `mdx` lists
//! what has to be compiled. Something that can run the MDX compiler compiles
//! it and writes the result to a file. `emit` links that result, compiles
//! the components, and writes every module to `<out>` as a file Node can
//! import. `npm run check:courses` drives all three.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use parameter_compiler::{Addresses, CompiledMdx, build_course};
use parameter_course::{Diagnostic, FileKind, Severity, bodies, mdx_sources, validate};
use serde::Serialize;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") if args.len() > 1 => check(&args[1..]),
        Some("mdx") => match args.as_slice() {
            [_, course] => print_mdx(Path::new(course)),
            _ => usage(),
        },
        Some("emit") => match args.as_slice() {
            [_, course, compiled, out] => emit(Path::new(course), Path::new(compiled), Path::new(out)),
            _ => usage(),
        },
        _ => usage(),
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: parameter check <course> [course...]\n       parameter mdx <course>\n       parameter emit <course> <compiled.json> <out>"
    );
    ExitCode::from(2)
}

fn check(courses: &[String]) -> ExitCode {
    let mut failed = false;
    for course in courses {
        let report = validate(PathBuf::from(course).as_path());
        if report.diagnostics.is_empty() {
            println!("ok: {course}");
            continue;
        }
        for diagnostic in &report.diagnostics {
            let severity = match diagnostic.severity {
                Severity::Error => "error",
                Severity::Warning => "warning",
            };
            println!("{severity}: {}", diagnostic.message);
            if let Some(path) = &diagnostic.path {
                println!("  --> {path}");
            }
        }
        if !report.ok() {
            failed = true;
        }
    }
    if failed { ExitCode::from(1) } else { ExitCode::SUCCESS }
}

fn print_mdx(course: &Path) -> ExitCode {
    match mdx_sources(course) {
        Ok(found) => {
            println!("{}", serde_json::to_string(&found).unwrap_or_default());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

#[derive(Serialize)]
struct Emitted {
    /// The lessons and prompts, as the module files to import and render.
    bodies: Vec<String>,
    failures: Vec<Diagnostic>,
}

/// How a module addresses what it imports when the modules are files on
/// disk: a relative path to the other file. `react` stays a bare name, which
/// Node finds in `node_modules`, and `parameter` is a file the caller writes.
struct OnDisk;

impl Addresses for OnDisk {
    fn course(&self, importer: &str, path: &str, _kind: FileKind) -> String {
        format!("{}.js", relative(importer, path))
    }

    fn app(&self, importer: &str, module: &str) -> String {
        if module == "parameter" {
            format!("{}.js", relative(importer, "__parameter"))
        } else {
            module.to_string()
        }
    }
}

/// The path from one course file to another, as an import writes it.
fn relative(from: &str, to: &str) -> String {
    let from: Vec<&str> = from.split('/').collect();
    let from = &from[..from.len() - 1];
    let to: Vec<&str> = to.split('/').collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts = vec![".."; from.len() - shared];
    parts.extend(&to[shared..]);
    let joined = parts.join("/");
    if joined.starts_with("..") {
        joined
    } else {
        format!("./{joined}")
    }
}

fn emit(course: &Path, compiled: &Path, out: &Path) -> ExitCode {
    let compiled: Vec<CompiledMdx> = match fs::read_to_string(compiled)
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
    {
        Ok(compiled) => compiled,
        Err(error) => {
            eprintln!("error: the compiled MDX could not be read: {error}");
            return ExitCode::from(2);
        }
    };
    let mut built = build_course(course, compiled, &OnDisk);
    // What a script gets when it imports a picture: where it is.
    for path in &built.media {
        built
            .modules
            .insert(path.clone(), format!("export default {path:?};\n"));
    }
    for (path, code) in &built.modules {
        let file = out.join(format!("{path}.js"));
        let written = file
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&file, code));
        if let Err(error) = written {
            eprintln!("error: {} could not be written: {error}", file.display());
            return ExitCode::from(2);
        }
    }
    let bodies = match bodies(course) {
        Ok(found) => found
            .into_iter()
            .map(|body| body.path)
            .filter(|path| built.modules.contains_key(path))
            .collect(),
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    let emitted = Emitted {
        bodies,
        failures: built.failures,
    };
    println!("{}", serde_json::to_string(&emitted).unwrap_or_default());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::relative;

    #[test]
    fn a_relative_import_is_from_the_importing_file() {
        assert_eq!(relative("topics/a/topic.mdx", "topics/a/Balance.tsx"), "./Balance.tsx");
        assert_eq!(
            relative("topics/a/q/question.mdx", "topics/a/Balance.tsx"),
            "../Balance.tsx"
        );
        assert_eq!(
            relative("topics/a/topic.mdx", "components/Listen.tsx"),
            "../../components/Listen.tsx"
        );
        assert_eq!(relative("topic.mdx", "__parameter"), "./__parameter");
    }
}
