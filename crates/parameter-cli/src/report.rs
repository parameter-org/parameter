//! Printing. What a person reads goes to stderr, in colour when stderr is a
//! terminal and `NO_COLOR` is not set. What a program reads, `--format json`
//! and the list of courses, goes to stdout.

use std::env;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

use parameter_course::{Diagnostic, Severity};
use serde::Serialize;

pub struct Out {
    color: bool,
}

impl Out {
    pub fn new(forced: Option<bool>) -> Self {
        let color = forced.unwrap_or_else(|| std::io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none());
        Self { color }
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    fn line(&self, text: &str) {
        let _ = writeln!(std::io::stderr(), "{text}");
    }

    pub fn error(&self, message: &str) {
        self.line(&format!("{}: {message}", self.paint("1;31", "error")));
    }

    pub fn note(&self, message: &str) {
        self.line(&format!("{}: {message}", self.paint("1;36", "note")));
    }

    /// A step that finished, such as `Created` or `Built`.
    pub fn status(&self, verb: &str, message: &str) {
        self.line(&format!("{:>9} {message}", self.paint("1;32", verb)));
    }

    pub fn diagnostic(&self, course: &Path, diagnostic: &Diagnostic) {
        let label = match diagnostic.severity {
            Severity::Error => self.paint("1;31", "error"),
            Severity::Warning => self.paint("1;33", "warning"),
        };
        self.line(&format!("{label}: {}", diagnostic.message));
        let place = match &diagnostic.path {
            Some(path) if course == Path::new(".") => PathBuf::from(path),
            Some(path) => course.join(path),
            None => course.to_path_buf(),
        };
        self.line(&format!("  {} {}", self.paint("1;34", "-->"), place.display()));
    }

    pub fn plain(&self, text: &str) {
        let _ = writeln!(std::io::stdout(), "{text}");
    }

    pub fn json(&self, value: &impl Serialize) {
        let text = serde_json::to_string_pretty(value).unwrap_or_default();
        let _ = writeln!(std::io::stdout(), "{text}");
    }
}

/// A path as a person would type it from where they are: relative to the
/// current folder, with `..` to go up, when both are on the same disk.
pub fn shown(path: &Path) -> PathBuf {
    let Some(here) = env::current_dir().ok().and_then(|dir| dir.canonicalize().ok()) else {
        return path.to_path_buf();
    };
    let target = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let from: Vec<_> = here.components().collect();
    let to: Vec<_> = target.components().collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    // A path far from here reads better whole than as a climb of `..`.
    if shared == 0 || from.len() - shared > 2 {
        return target;
    }
    let mut relative = PathBuf::new();
    for _ in shared..from.len() {
        relative.push("..");
    }
    for part in &to[shared..] {
        relative.push(part);
    }
    if relative.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        relative
    }
}

pub fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}
