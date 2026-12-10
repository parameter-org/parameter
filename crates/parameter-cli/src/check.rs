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

use parameter_compiler::{AppImports, write_dist};
use parameter_course::{Course, Diagnostic, LOCK, Severity, load_course};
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

pub fn run(
    out: &Out,
    path: &Path,
    select: &Select,
    quick: bool,
    locked: bool,
    format: Format,
) -> Result<bool, Failure> {
    let dirs = select::courses(path, select)?;
    let mut toolkit = None;
    let mut reports = Vec::new();
    for dir in &dirs {
        reports.push(check(dir, quick, locked, &mut toolkit)?);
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

fn check(dir: &Path, quick: bool, locked: bool, toolkit: &mut Option<Toolkit>) -> Result<Report, Failure> {
    let (course, mut diagnostics) = Course::load(dir);
    if locked {
        // A release keeps its history: a lock file out of date is an error.
        for diagnostic in &mut diagnostics {
            if diagnostic.path.as_deref() == Some(LOCK) {
                diagnostic.severity = Severity::Error;
            }
        }
        if !dir.join(LOCK).is_file() {
            diagnostics.push(Diagnostic {
                severity: Severity::Error,
                message: format!(
                    "there is no {LOCK}, so a topic that moves starts learners over. Run `parameter lock`"
                ),
                path: Some(LOCK.into()),
            });
        }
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
    let dist = write_dist(
        &course,
        compiled.compiled,
        &scratch,
        &AppImports::Folder("__app".into()),
    )?;
    let built_clean = compiled_clean && dist.failures.is_empty();
    report.diagnostics.extend(dist.failures);
    // A body that imports something that did not build fails to render for the
    // same reason, so it is rendered only when the build is clean.
    if built_clean {
        let failures = toolkit.render(&scratch, &dist.bodies)?;
        report.diagnostics.extend(failures.into_iter().map(error));
        report.summary = format!(
            "{counts}; {} built and rendered",
            plural(dist.bodies.len(), "lesson or question", "lessons and questions")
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
