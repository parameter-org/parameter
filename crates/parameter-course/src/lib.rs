//! The course side of Parameter: the course model.
//!
//! A course is a folder with a `parameter.toml` and a `src/` folder of MDX
//! files. This crate reads the manifest, finds courses, checks the course,
//! lists what has to be compiled, and says what each question's check means
//! and where each import leads. Turning a course into modules is
//! `parameter-compiler`, which follows the rules here. Nothing here knows
//! about a learner: a player takes a [`Course`], and `parameter-log` joins a learner's log to it.

mod body;
mod check;
mod course;
mod error;
mod files;
mod graph;
mod history;
mod manifest;
mod mdx;
mod parse;
mod source;
mod sources;
mod validate;

pub use check::{Answer, Graded};
pub use course::Course;
pub use error::Error;
pub use files::{FileKind, Import, course_path, kind_of, resolve_import};
pub use history::{Changes, Guess, History, LOCK, Moved};
pub use manifest::{CourseManifest, MANIFEST, SRC, VERSION, Version, find_course, find_courses, load_course};
pub use mdx::{DIALECT, ELEMENTS, Element, Mdx, Reference, imported_elements};
pub use parse::{
    COURSE_PREFIX, Check, QUESTION_FILE, Question, QuestionRead, TOPIC_FILE, Topic, read_question, with_requires,
};
pub use source::{remote_source, revision};
pub use validate::{CourseBody, Diagnostic, Outline, OutlineTopic, Report, Severity, outline, validate};
