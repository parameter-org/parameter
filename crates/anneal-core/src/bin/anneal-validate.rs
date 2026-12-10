//! Check a course folder from the command line.
//!
//!   anneal-validate <course>...                    the pass over the folder
//!   anneal-validate --mdx <course>                 every MDX file, as JSON
//!   anneal-validate --emit <course> <compiled> <out>
//!
//! The last two are the two halves of a build outside the app. `--mdx` lists
//! what has to be compiled. Something that can run the MDX compiler compiles
//! it and writes the result to a file. `--emit` links that result, compiles
//! the components, and writes every module to `<out>` as a file Node can
//! import. `npm run check:courses` drives all three.

use std::collections::{BTreeMap, VecDeque};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anneal_core::{
    Addresses, FileKind, Severity, bodies, compile_script, kind_of, link_mdx, mdx_sources, validate,
};
use serde::{Deserialize, Serialize};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("--mdx") => match args.as_slice() {
            [_, course] => print_mdx(Path::new(course)),
            _ => usage(),
        },
        Some("--emit") => match args.as_slice() {
            [_, course, compiled, out] => emit(Path::new(course), Path::new(compiled), Path::new(out)),
            _ => usage(),
        },
        Some(_) => check(&args),
        None => usage(),
    }
}

fn usage() -> ExitCode {
    eprintln!(
        "usage: anneal-validate <course> [course...]\n       anneal-validate --mdx <course>\n       anneal-validate --emit <course> <compiled.json> <out>"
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

#[derive(Deserialize)]
struct Compiled {
    path: String,
    code: String,
}

#[derive(Serialize)]
struct Failure {
    path: String,
    message: String,
}

#[derive(Serialize)]
struct Emitted {
    /// The lessons and prompts, as the module files to import and render.
    bodies: Vec<String>,
    failures: Vec<Failure>,
}

/// How a module addresses what it imports when the modules are files on
/// disk: a relative path to the other file. `react` stays a bare name, which
/// Node finds in `node_modules`, and `anneal` is a file the caller writes.
struct OnDisk;

impl Addresses for OnDisk {
    fn course(&self, importer: &str, path: &str, _kind: FileKind) -> String {
        format!("{}.js", relative(importer, path))
    }

    fn app(&self, importer: &str, module: &str) -> String {
        if module == "anneal" {
            format!("{}.js", relative(importer, "__anneal"))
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
    if joined.starts_with("..") { joined } else { format!("./{joined}") }
}

fn emit(course: &Path, compiled: &Path, out: &Path) -> ExitCode {
    let compiled: Vec<Compiled> = match fs::read_to_string(compiled)
        .map_err(|error| error.to_string())
        .and_then(|text| serde_json::from_str(&text).map_err(|error| error.to_string()))
    {
        Ok(compiled) => compiled,
        Err(error) => {
            eprintln!("error: the compiled MDX could not be read: {error}");
            return ExitCode::from(2);
        }
    };
    let mut modules = BTreeMap::new();
    let mut failures = Vec::new();
    let mut wanted = VecDeque::new();
    for file in compiled {
        match link_mdx(course, &file.path, &file.code, &OnDisk) {
            Ok(module) => {
                wanted.extend(module.imports);
                modules.insert(file.path, module.code);
            }
            Err(error) => failures.push(Failure {
                path: file.path,
                message: error.to_string(),
            }),
        }
    }
    while let Some(path) = wanted.pop_front() {
        if modules.contains_key(&path) || failures.iter().any(|failure| failure.path == path) {
            continue;
        }
        match kind_of(&path) {
            Some(FileKind::Script) => match compile_script(course, &path, &OnDisk) {
                Ok(module) => {
                    wanted.extend(module.imports);
                    modules.insert(path, module.code);
                }
                Err(error) => failures.push(Failure {
                    path,
                    message: error.to_string(),
                }),
            },
            // What a script gets when it imports a picture: where it is.
            Some(FileKind::Media(_)) => {
                modules.insert(path.clone(), format!("export default {path:?};\n"));
            }
            _ => {}
        }
    }
    for (path, code) in &modules {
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
        Ok(found) => found.into_iter().map(|body| body.path).filter(|path| modules.contains_key(path)).collect(),
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    println!("{}", serde_json::to_string(&Emitted { bodies, failures }).unwrap_or_default());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::relative;

    #[test]
    fn a_relative_import_is_from_the_importing_file() {
        assert_eq!(relative("topics/a/topic.mdx", "topics/a/Balance.tsx"), "./Balance.tsx");
        assert_eq!(relative("topics/a/questions/q/question.mdx", "topics/a/Balance.tsx"), "../../Balance.tsx");
        assert_eq!(relative("topics/a/topic.mdx", "components/Listen.tsx"), "../../components/Listen.tsx");
        assert_eq!(relative("topic.mdx", "__anneal"), "./__anneal");
    }
}
