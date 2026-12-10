//! A course, loaded: what the course side hands to anything that studies it.
//!
//! Loading reads the folder in the one pass and keeps what it found. A study
//! tool takes a `Course` and never reads the folder itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::build;
use crate::error::Error;
use crate::parse::{Question, Topic};
use crate::validate::{self, CourseBody, Diagnostic, Severity};

/// A course that loaded with no error.
#[derive(Debug, Clone)]
pub struct Course {
    /// The folder it was loaded from.
    pub root: PathBuf,
    /// The `id` in `course.toml`, when it has one.
    pub id: Option<String>,
    pub title: String,
    /// Topic name to the topic.
    pub topics: BTreeMap<String, Topic>,
    /// Question name to the question.
    pub questions: BTreeMap<String, Question>,
    /// Topic name to its question names, in the order they are asked.
    pub question_order: BTreeMap<String, Vec<String>>,
}

impl Course {
    /// Load a course, and return everything the pass over the folder found.
    /// The course is `None` when the pass reports an error.
    pub fn load(root: &Path) -> (Option<Self>, Vec<Diagnostic>) {
        let (files, diagnostics) = validate::read(root);
        if diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
        {
            return (None, diagnostics);
        }
        let (id, title) = files.course.map(|course| (course.id, course.title)).unwrap_or_default();
        let course = Self {
            root: root.to_path_buf(),
            id,
            title,
            topics: files.topics,
            questions: files.questions,
            question_order: files.question_order,
        };
        (Some(course), diagnostics)
    }

    /// Every MDX file of the course that has to be compiled: each lesson,
    /// prompt, and snippet, as the whole file.
    pub fn mdx_sources(&self) -> Result<Vec<CourseBody>, Error> {
        let lessons = self
            .topics
            .values()
            .filter(|topic| !topic.lesson.is_empty())
            .map(Topic::lesson_path);
        let prompts = self.questions.values().map(|question| question.file.clone());
        build::sources(&self.root, lessons.chain(prompts).collect())
    }
}
