//! Printing. What a person reads goes to stderr, in colour when the terminal
//! takes it, as `anstream` decides: not when stderr is piped, and not under
//! `NO_COLOR`, while `CLICOLOR_FORCE` asks for it. What a program reads,
//! `--format json` and the list of courses, goes to stdout.

use std::env;
use std::io::Write;
use std::path::{Path, PathBuf};

use anstream::ColorChoice;
use anstyle::{AnsiColor, Style};
use parameter_course::{Diagnostic, Severity};
use serde::Serialize;

const ERROR: Style = AnsiColor::Red.on_default().bold();
const WARNING: Style = AnsiColor::Yellow.on_default().bold();
const NOTE: Style = AnsiColor::Cyan.on_default().bold();
const DONE: Style = AnsiColor::Green.on_default().bold();
const PLACE: Style = AnsiColor::Blue.on_default().bold();

pub struct Out {
    color: ColorChoice,
}

impl Out {
    pub fn new(color: ColorChoice) -> Self {
        Self { color }
    }

    /// The stream strips the styles again when there is to be no colour.
    fn paint(style: Style, text: &str) -> String {
        format!("{style}{text}{style:#}")
    }

    fn line(&self, text: &str) {
        let _ = writeln!(anstream::AutoStream::new(std::io::stderr(), self.color), "{text}");
    }

    pub fn error(&self, message: &str) {
        self.line(&format!("{}: {message}", Self::paint(ERROR, "error")));
    }

    pub fn note(&self, message: &str) {
        self.line(&format!("{}: {message}", Self::paint(NOTE, "note")));
    }

    /// A step that finished, such as `Created` or `Built`.
    pub fn status(&self, verb: &str, message: &str) {
        // Padded before it is painted, as the escapes take no room on screen.
        self.line(&format!("{} {message}", Self::paint(DONE, &format!("{verb:>9}"))));
    }

    pub fn diagnostic(&self, course: &Path, diagnostic: &Diagnostic) {
        let label = match diagnostic.severity {
            Severity::Error => Self::paint(ERROR, "error"),
            Severity::Warning => Self::paint(WARNING, "warning"),
        };
        self.line(&format!("{label}: {}", diagnostic.message));
        let place = match &diagnostic.path {
            Some(path) if course == Path::new(".") => PathBuf::from(path),
            Some(path) => course.join(path),
            None => course.to_path_buf(),
        };
        self.line(&format!("  {} {}", Self::paint(PLACE, "-->"), place.display()));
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
