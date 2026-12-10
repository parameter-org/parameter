//! Checking the types of a course's components, with the course's own
//! TypeScript.
//!
//! The build removes types without checking them, so this is the one place a
//! type error in a component is found. It runs when the course has a
//! `tsconfig.json`, with the `tsc` in a `node_modules` in the course or a
//! folder above it, which is what `npm install` puts there. A `tsc` elsewhere
//! on the machine is not used: it would not have the course's `@types/react`.

use std::path::{Path, PathBuf};
use std::process::Command;

use parameter_course::{Diagnostic, Severity};

pub enum Types {
    /// The course has no `tsconfig.json`, so it asks for no type check.
    NotAsked,
    /// The course asks for one, and there is no TypeScript to run it with.
    NoTypeScript,
    Checked(Vec<Diagnostic>),
}

pub fn check(course: &Path) -> Types {
    if !course.join("tsconfig.json").is_file() {
        return Types::NotAsked;
    }
    let Some(tsc) = find_tsc(course) else {
        return Types::NoTypeScript;
    };
    let output = match Command::new(&tsc)
        .args(["--noEmit", "--pretty", "false", "-p", "."])
        .current_dir(course)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            return Types::Checked(vec![Diagnostic {
                severity: Severity::Error,
                message: format!("TypeScript could not be started: {error}"),
                path: Some("tsconfig.json".into()),
            }]);
        }
    };
    let text = String::from_utf8_lossy(&output.stdout);
    Types::Checked(text.lines().filter_map(parse_line).collect())
}

/// `src/a/Pick.tsx(3,8): error TS2322: Type ...`, as a diagnostic.
fn parse_line(line: &str) -> Option<Diagnostic> {
    let (place, rest) = line.split_once(": error ")?;
    let (file, position) = match place.rsplit_once('(') {
        Some((file, position)) if position.ends_with(')') => (file, Some(position.trim_end_matches(')'))),
        _ => (place, None),
    };
    let message = match position.and_then(|position| position.split_once(',')) {
        Some((line, column)) => format!("{rest} (line {line}, column {column})"),
        None => rest.to_string(),
    };
    Some(Diagnostic {
        severity: Severity::Error,
        message,
        path: Some(file.replace('\\', "/")),
    })
}

fn find_tsc(course: &Path) -> Option<PathBuf> {
    let name = if cfg!(windows) { "tsc.cmd" } else { "tsc" };
    course
        .ancestors()
        .map(|dir| dir.join("node_modules/.bin").join(name))
        .find(|tsc| tsc.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_type_error_names_its_file_and_line() {
        let found =
            parse_line("src/a/Pick.tsx(3,8): error TS2322: Type 'string' is not assignable to type 'number'.").unwrap();
        assert_eq!(found.path.as_deref(), Some("src/a/Pick.tsx"));
        assert_eq!(
            found.message,
            "TS2322: Type 'string' is not assignable to type 'number'. (line 3, column 8)"
        );
        assert!(parse_line("Found 1 error.").is_none());
    }
}
