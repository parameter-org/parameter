//! The course side of Parameter: the course format.
//!
//! A course is a folder of MDX files. This crate reads it, checks it, lists
//! what has to be compiled, and says what each question's check means and
//! where each import leads. Turning a course into modules is
//! `parameter-compiler`, which follows the rules here. It knows nothing about a learner: no attempt log, no memory
//! model, no schedule. That is `parameter-study`, which takes a [`Course`]
//! from here.

mod check;
mod course;
mod error;
mod files;
mod graph;
mod parse;
mod rating;
mod sources;
mod validate;

pub use check::{Answer, Graded};
pub use course::Course;
pub use error::Error;
pub use files::{FileKind, Import, course_path, kind_of, resolve_import};
pub use parse::{Check, CourseFile, Question, Topic, load_course};
pub use rating::Rating;
pub use sources::mdx_sources;
pub use validate::{CourseBody, Diagnostic, Report, Severity, bodies, validate};
