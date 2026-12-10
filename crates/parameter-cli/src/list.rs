//! `parameter list`: the course you are in, or every course below a folder.

use std::path::{Path, PathBuf};

use parameter_course::{Course, Severity, find_course, find_courses, load_course};
use serde::Serialize;

use crate::report::{Out, plural, shown};
use crate::{Failure, Format};

#[derive(Serialize)]
struct Entry {
    name: Option<String>,
    title: Option<String>,
    path: PathBuf,
    /// Null when the course has errors and does not load.
    topics: Option<usize>,
    questions: Option<usize>,
    errors: usize,
}

pub fn run(out: &Out, path: &Path, format: Format) -> Result<bool, Failure> {
    let dirs = match find_course(path) {
        Some(course) => vec![course],
        None => find_courses(path),
    };
    let entries: Vec<Entry> = dirs
        .iter()
        .map(|dir| {
            let manifest = load_course(dir).ok();
            let (course, diagnostics) = Course::load(dir);
            Entry {
                name: manifest.as_ref().map(|m| m.name.clone()),
                title: manifest.as_ref().map(|m| m.title.clone()),
                path: shown(dir),
                topics: course.as_ref().map(|c| c.topics.len()),
                questions: course.as_ref().map(|c| c.questions.len()),
                errors: diagnostics.iter().filter(|d| d.severity == Severity::Error).count(),
            }
        })
        .collect();
    match format {
        Format::Json => out.json(&entries),
        Format::Human => {
            let rows: Vec<[String; 4]> = entries
                .iter()
                .map(|entry| {
                    let size = match (entry.topics, entry.questions) {
                        (Some(topics), Some(questions)) => format!(
                            "{}, {}",
                            plural(topics, "topic", "topics"),
                            plural(questions, "question", "questions")
                        ),
                        _ => format!("does not load: {}", plural(entry.errors, "error", "errors")),
                    };
                    [
                        entry.name.clone().unwrap_or_else(|| "?".into()),
                        entry.title.clone().unwrap_or_default(),
                        entry.path.display().to_string(),
                        size,
                    ]
                })
                .collect();
            let width = |column: usize| rows.iter().map(|row| row[column].chars().count()).max().unwrap_or(0);
            let (name, title, place) = (width(0), width(1), width(2));
            for row in &rows {
                out.plain(&format!(
                    "{:name$}  {:title$}  {:place$}  {}",
                    row[0], row[1], row[2], row[3]
                ));
            }
        }
    }
    Ok(true)
}
