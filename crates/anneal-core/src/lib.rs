//! Deterministic learning mechanics.
//!
//! A course repo holds the topic graph. A private attempt log holds
//! progress. [`next_question`] replays that log and chooses the next question. A
//! model never chooses an interval, a prerequisite, or the next task.

mod build;
mod course;
mod error;
mod files;
mod parse;
mod scheduler;
mod validate;

pub use build::{
    Addresses, Built, CompiledMdx, FileKind, Module, build_course, compile_script, kind_of, link_mdx, mdx_sources,
};
pub use course::{CheckView, Course, CourseSnapshot, Outcome, Reply, Status, Step, TopicCard};
pub use error::Error;
pub use files::{clean, course_path};
pub use parse::{APP_MODULES, Check, CourseFile, JSX_RUNTIME, QuestionFile, TopicFile, load_course};
pub use scheduler::{
    Attempt, Graph, Kind, Memory, Next, PASSES, PracticeSpec, Progress, Rating, Task, TopicSpec, TopicView,
    next_question, progress,
};
pub use validate::{CourseBody, Diagnostic, Report, Severity, bodies, validate};
