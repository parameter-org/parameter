//! `parameter check`: everything that can be known about a course before a
//! learner opens it.
//!
//! 1. The folder and the headers, in one pass.
//! 2. The components' types, when the course has a `tsconfig.json` and
//!    TypeScript is installed in it.
//! 3. The build: every lesson, question, and component compiled, and every
//!    import linked, by Parameter's builder.
//!
//! None of it runs course code.

use std::path::{Path, PathBuf};

use parameter_compiler::{Addresses, build_course};
use parameter_course::{Course, Diagnostic, FileKind, LOCK, MANIFEST, Severity, load_course};
use serde::Serialize;

use crate::report::{Out, plural, shown};
use crate::types::{self, Types};
use crate::{Failure, Format, Select, select};

#[derive(Serialize)]
struct Report {
    /// The course's title, when its manifest could be read.
    title: Option<String>,
    /// Where the course comes from, which identifies it, when its manifest
    /// could be read.
    source: Option<String>,
    path: PathBuf,
    ok: bool,
    diagnostics: Vec<Diagnostic>,
    /// What was not checked, and why.
    notes: Vec<String>,
    #[serde(skip)]
    summary: String,
}

pub fn run(out: &Out, path: &Path, select: &Select, format: Format) -> Result<bool, Failure> {
    let dirs = select::courses(path, select)?;
    let mut reports = Vec::new();
    for dir in &dirs {
        reports.push(check(dir));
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

fn check(dir: &Path) -> Report {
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
    let manifest = load_course(dir).ok();
    // A course in a Git checkout usually names the address its remote gives.
    // When it names another, it is a fork of that course, or a copied
    // template whose source was never changed.
    if let Some(manifest) = &manifest
        && let Some(remote) = parameter_course::remote_source(dir)
        && remote != manifest.source
    {
        diagnostics.push(Diagnostic {
            severity: Severity::Warning,
            message: format!(
                "`source` is \"{}\", and the repository's remote gives \"{remote}\". A copy that is a course of its own writes `source = \"{remote}\"`; a fork that stays the same course keeps the original's",
                manifest.source
            ),
            path: Some(MANIFEST.into()),
        });
    }
    let mut report = Report {
        title: manifest.as_ref().map(|manifest| manifest.title.clone()),
        source: manifest.map(|manifest| manifest.source),
        path: dir.to_path_buf(),
        ok: false,
        diagnostics,
        notes: Vec::new(),
        summary: String::new(),
    };
    let Some(course) = course else {
        return finish(report);
    };
    match types::check(dir) {
        Types::NotAsked => {}
        Types::NoTypeScript => report.notes.push(
            "the components' types were not checked: there is a tsconfig.json and no TypeScript. Run `npm install` in the course, or delete tsconfig.json".into(),
        ),
        Types::Checked(found) => report.diagnostics.extend(found),
    }
    let built = build_course(&course, &AsWritten);
    report.diagnostics.extend(built.failures);
    report.summary = format!(
        "{}, {}; {} built",
        plural(course.topics.len(), "topic", "topics"),
        plural(course.questions.len(), "question", "questions"),
        plural(course.body_paths().len(), "lesson or question", "lessons and questions")
    );
    finish(report)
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

/// The builder needs an address for every import. `check` keeps none of the
/// modules it builds, so each import keeps the path it was resolved to.
struct AsWritten;

impl Addresses for AsWritten {
    fn course(&self, _importer: &str, path: &str, _kind: FileKind) -> String {
        path.to_string()
    }

    fn app(&self, _importer: &str, module: &str) -> String {
        module.to_string()
    }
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
