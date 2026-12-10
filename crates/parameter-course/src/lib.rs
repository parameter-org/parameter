//! The course side of Parameter: the course model.
//!
//! A course is a folder with a `parameter.toml` and a source folder of MDX
//! files. This crate reads the manifest, finds workspaces, checks the course,
//! lists what has to be compiled, and says what each question's check means
//! and where each import leads. Turning a course into modules is
//! `parameter-compiler`, which follows the rules here. Nothing here knows
//! about a learner: that is `parameter-study`, which takes a [`Course`].

mod check;
mod course;
mod error;
mod files;
mod graph;
mod manifest;
mod parse;
mod rating;
mod sources;
mod validate;

pub use check::{Answer, Graded};
pub use course::Course;
pub use error::Error;
pub use files::{FileKind, Import, course_path, kind_of, resolve_import};
pub use manifest::{CourseManifest, DEFAULT_SRC, FORMAT, MANIFEST, Project, Workspace, load_course, valid_name};
pub use parse::{Check, Question, Topic};
pub use rating::Rating;
pub use validate::{CourseBody, Diagnostic, Report, Severity, validate};
