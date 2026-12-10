use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use anneal_core::{Severity, bodies, validate};

fn main() -> ExitCode {
    let mut courses: Vec<String> = env::args().skip(1).collect();
    // `--bodies <course>` prints every lesson and prompt as JSON, for the
    // check that builds them. It is how that check finds the files, so there
    // is one set of rules for what a topic and a question are.
    if courses.first().is_some_and(|arg| arg == "--bodies") {
        courses.remove(0);
        let [course] = courses.as_slice() else {
            eprintln!("usage: anneal-validate --bodies <course>");
            return ExitCode::from(2);
        };
        return match bodies(PathBuf::from(course).as_path()) {
            Ok(found) => {
                println!("{}", serde_json::to_string(&found).unwrap_or_default());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::from(1)
            }
        };
    }
    if courses.is_empty() {
        eprintln!("usage: anneal-validate <course> [course...]");
        return ExitCode::from(2);
    }
    let mut failed = false;
    for course in courses {
        let report = validate(PathBuf::from(&course).as_path());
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
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
