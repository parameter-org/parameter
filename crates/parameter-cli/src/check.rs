//! `parameter check`: everything that can be known about a course before a
//! learner opens it.
//!
//! 1. The folder and the headers, in one pass, with no course code run.
//! 2. The components' types, when the course has a `tsconfig.json`.
//! 3. The build: every lesson and question compiled, and every import linked.
//! 4. A render of every lesson and question, so a component that throws is
//!    found here.
//!
//! `--quick` stops after the first two, and needs no Node.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use parameter_compiler::{Addresses, build_course};
use parameter_course::{Course, Diagnostic, Error, FileKind, LOCK, Severity, load_course};
use serde::Serialize;

use crate::report::{Out, plural, shown};
use crate::toolkit::{Problem, Toolkit};
use crate::types::{self, Types};
use crate::{Failure, Format, Select, select};

#[derive(Serialize)]
struct Report {
    /// The course's title, when its manifest could be read.
    title: Option<String>,
    /// Where the course comes from, which identifies it.
    source: String,
    path: PathBuf,
    ok: bool,
    diagnostics: Vec<Diagnostic>,
    /// What was not checked, and why.
    notes: Vec<String>,
    #[serde(skip)]
    summary: String,
}

pub fn run(out: &Out, path: &Path, select: &Select, quick: bool, format: Format) -> Result<bool, Failure> {
    let dirs = select::courses(path, select)?;
    let mut toolkit = None;
    let mut reports = Vec::new();
    for dir in &dirs {
        reports.push(check(dir, quick, &mut toolkit)?);
    }
    match format {
        Format::Json => out.json(&reports),
        Format::Human => {
            for report in &reports {
                print(out, report);
            }
            if reports.len() > 1 {
                let failed = reports.iter().filter(|report| !report.ok).count();
                if failed == 0 {
                    out.status(
                        "Finished",
                        &format!("{} checked, no errors", plural(reports.len(), "course", "courses")),
                    );
                } else {
                    out.error(&format!(
                        "{} of {} have errors",
                        plural(failed, "course", "courses"),
                        reports.len()
                    ));
                }
            }
        }
    }
    Ok(reports.iter().all(|report| report.ok))
}

fn check(dir: &Path, quick: bool, toolkit: &mut Option<Toolkit>) -> Result<Report, Failure> {
    let (course, mut diagnostics) = Course::load(dir);
    // The lock file has to account for every change to the topics. A player
    // still opens a course whose lock file is out of date, so the course
    // format calls it a warning; for an author it is a mistake to fix.
    for diagnostic in &mut diagnostics {
        if diagnostic.path.as_deref() == Some(LOCK) {
            diagnostic.severity = Severity::Error;
        }
    }
    if !dir.join(LOCK).is_file() {
        diagnostics.push(Diagnostic {
            severity: Severity::Error,
            message: format!(
                "there is no {LOCK}, so a topic that moves starts learners over. Run `parameter lock` to start it"
            ),
            path: Some(LOCK.into()),
        });
    }
    let mut report = Report {
        title: load_course(dir).ok().map(|manifest| manifest.title),
        source: parameter_course::source(dir),
        path: dir.to_path_buf(),
        ok: false,
        diagnostics,
        notes: Vec::new(),
        summary: String::new(),
    };
    let Some(course) = course else {
        return Ok(finish(report));
    };
    match types::check(dir) {
        Types::NotAsked => {}
        Types::NoTypeScript => report.notes.push(
            "the components' types were not checked: there is a tsconfig.json and no TypeScript. Run `npm install` in the course, or delete tsconfig.json".into(),
        ),
        Types::Checked(found) => report.diagnostics.extend(found),
    }
    let counts = format!(
        "{}, {}",
        plural(course.topics.len(), "topic", "topics"),
        plural(course.questions.len(), "question", "questions")
    );
    if quick {
        report.summary = format!("{counts}; the folder and the headers");
        return Ok(finish(report));
    }
    let toolkit = match toolkit {
        Some(toolkit) => toolkit,
        None => toolkit.insert(Toolkit::find()?),
    };
    let sources = course.mdx_sources()?;
    let compiled = toolkit.compile(&sources)?;
    let compiled_clean = compiled.failures.is_empty();
    report.diagnostics.extend(compiled.failures.into_iter().map(error));
    let scratch = scratch_folder()?;
    let mut built = build_course(&course, compiled.compiled, &Scratch);
    let built_clean = compiled_clean && built.failures.is_empty();
    report.diagnostics.append(&mut built.failures);
    // A body that imports something that did not build fails to render for the
    // same reason, so it is rendered only when the build is clean.
    if built_clean {
        write_scratch(&scratch, &built)?;
        let bodies: Vec<String> = course
            .body_paths()
            .into_iter()
            .filter(|path| built.modules.contains_key(path))
            .collect();
        let failures = toolkit.render(&scratch, &bodies)?;
        report.diagnostics.extend(failures.into_iter().map(error));
        report.summary = format!(
            "{counts}; {} built and rendered",
            plural(bodies.len(), "lesson or question", "lessons and questions")
        );
    }
    let _ = fs::remove_dir_all(&scratch);
    Ok(finish(report))
}

fn finish(mut report: Report) -> Report {
    report.diagnostics.sort_by(|left, right| {
        left.severity
            .cmp(&right.severity)
            .then(left.path.cmp(&right.path))
            .then(left.message.cmp(&right.message))
    });
    report.diagnostics.dedup();
    report.ok = !has_errors(&report.diagnostics);
    report
}

fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics.iter().any(|d| d.severity == Severity::Error)
}

fn error(problem: Problem) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        message: problem.message,
        path: Some(problem.path),
    }
}

/// The folder in the scratch build that the toolkit writes `react`,
/// `react/jsx-runtime`, and `parameter` to, since Node has no import map.
const APP_FOLDER: &str = "__app";

/// Addresses for the scratch build the render reads from disk: a relative
/// path to the other file's module, and the toolkit's copies of what the app
/// provides.
struct Scratch;

impl Addresses for Scratch {
    fn course(&self, importer: &str, path: &str, _kind: FileKind) -> String {
        format!("{}.js", relative(importer, path))
    }

    fn app(&self, importer: &str, module: &str) -> String {
        format!("{}.js", relative(importer, &format!("{APP_FOLDER}/{module}")))
    }
}

/// Write every module of the build into `out`, at its course path with `.js`
/// added. A media file a script imports gets a module whose default export
/// is the file's address; rendering to a string never fetches it.
fn write_scratch(out: &Path, built: &parameter_compiler::Built) -> Result<(), Error> {
    let media = built.media.iter().map(|path| {
        let file = path.rsplit('/').next().unwrap_or(path);
        let code = format!(
            "export default new URL({:?}, import.meta.url).href;\n",
            format!("./{file}")
        );
        (path, code)
    });
    for (path, code) in built
        .modules
        .iter()
        .map(|(path, code)| (path, code.clone()))
        .chain(media)
    {
        let file = out.join(format!("{path}.js"));
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).map_err(|error| Error::new(format!("{}: {error}", parent.display())))?;
        }
        fs::write(&file, code).map_err(|error| Error::new(format!("{}: {error}", file.display())))?;
    }
    Ok(())
}

/// The path from one file to another, both relative to the same folder, as
/// an import writes it.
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

/// A fresh folder for one course's build, which is removed afterwards.
fn scratch_folder() -> Result<PathBuf, Failure> {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = env::temp_dir().join(format!("parameter-check-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    Ok(dir)
}

fn print(out: &Out, report: &Report) {
    let place = shown(&report.path);
    for diagnostic in &report.diagnostics {
        out.diagnostic(&place, diagnostic);
    }
    for note in &report.notes {
        out.note(note);
    }
    let name = report.title.clone().unwrap_or_else(|| place.display().to_string());
    let errors = report
        .diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = report.diagnostics.len() - errors;
    if report.ok {
        let warned = if warnings > 0 {
            format!(", {}", plural(warnings, "warning", "warnings"))
        } else {
            String::new()
        };
        out.status(
            "Checked",
            &format!("{name} ({}): {}{warned}", place.display(), report.summary),
        );
    } else {
        out.error(&format!(
            "{name} ({}) has {}{}",
            place.display(),
            plural(errors, "error", "errors"),
            if warnings > 0 {
                format!(" and {}", plural(warnings, "warning", "warnings"))
            } else {
                String::new()
            }
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::relative;

    #[test]
    fn a_relative_import_is_from_the_importing_file() {
        assert_eq!(relative("src/a/topic.mdx", "src/a/Balance.tsx"), "./Balance.tsx");
        assert_eq!(relative("src/a/q/question.mdx", "src/a/Balance.tsx"), "../Balance.tsx");
        assert_eq!(
            relative("src/a/topic.mdx", "src/components/Listen.tsx"),
            "../components/Listen.tsx"
        );
        assert_eq!(
            relative("src/topic.mdx", "__app/react/jsx-runtime"),
            "../__app/react/jsx-runtime"
        );
    }
}
