//! A course, loaded: what the course side hands to anything that studies it.
//!
//! Loading reads the folder in the one pass and keeps what it found. A study
//! tool takes a `Course` and never reads the folder itself.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::manifest::CourseManifest;
use crate::parse::{Question, Topic};
use crate::validate::{self, CourseBody, Diagnostic, Severity};

/// A course that loaded with no error.
#[derive(Debug, Clone)]
pub struct Course {
    /// The folder it was loaded from: where `parameter.toml` is.
    pub root: PathBuf,
    /// What `parameter.toml` says.
    pub manifest: CourseManifest,
    /// Topic name to the topic.
    pub topics: BTreeMap<String, Topic>,
    /// Question name to the question.
    pub questions: BTreeMap<String, Question>,
    /// Topic name to its question names, in the order they are asked.
    pub question_order: BTreeMap<String, Vec<String>>,
    /// The course's `parameter.lock`: what became of each topic name that left
    /// the course. Empty when it has none.
    pub history: crate::history::History,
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
        let Some(manifest) = files.course else {
            return (None, diagnostics);
        };
        let course = Self {
            root: root.to_path_buf(),
            manifest,
            topics: files.topics,
            questions: files.questions,
            question_order: files.question_order,
            history: files.history.unwrap_or_default(),
        };
        (Some(course), diagnostics)
    }

    /// The course path of every lesson and every prompt, in path order: the
    /// bodies a learner can be shown.
    pub fn body_paths(&self) -> Vec<String> {
        let lessons = self
            .topics
            .values()
            .filter(|topic| !topic.lesson.is_empty())
            .map(Topic::lesson_path);
        let prompts = self.questions.values().map(|question| question.file.clone());
        let mut paths: Vec<String> = lessons.chain(prompts).collect();
        paths.sort();
        paths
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
        crate::sources::sources(&self.root, crate::manifest::SRC, lessons.chain(prompts).collect())
    }
}
