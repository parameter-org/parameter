//! The course side of Parameter: the course format.
//!
//! A course is a folder of MDX files. This crate reads it, checks it, and
//! builds it into modules a page can load, and it says what each question's
//! check means. It knows nothing about a learner: no attempt log, no memory
//! model, no schedule. That is `parameter-study`, which takes a [`Course`]
//! from here.

mod build;
mod check;
mod course;
mod error;
mod files;
mod graph;
mod parse;
mod rating;
mod validate;

pub use build::{Addresses, Built, CompiledMdx, FileKind, build_course, kind_of, mdx_sources};
pub use check::{Answer, Graded};
pub use course::Course;
pub use error::Error;
pub use files::course_path;
pub use parse::{Check, CourseFile, Question, Topic, load_course};
pub use rating::Rating;
pub use validate::{CourseBody, Diagnostic, Report, Severity, bodies, validate};
