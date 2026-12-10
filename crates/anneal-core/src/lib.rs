//! Deterministic learning mechanics.
//!
//! A course repo holds the topic graph. A private attempt log holds
//! progress. [`next_question`] replays that log and chooses the next question. A
//! model never chooses an interval, a prerequisite, or the next task.

mod config;
mod course;
mod error;
mod files;
mod scheduler;
mod validate;
mod parse;

pub use config::retention_target;
pub use course::{
    CheckView, CourseSnapshot, Outcome, Reply, Step, TopicCard, current_step, snapshot,
    submit_attempt,
};
pub use error::Error;
pub use files::{CourseFileBody, course_file, fingerprint};
pub use parse::{Check, CourseFile, QuestionFile, Status, TopicFile};
pub use scheduler::{
    Attempt, Graph, Kind, Memory, Next, PASSES, PracticeSpec, Progress, Task, TopicSpec,
    TopicView, next_question, progress,
};
pub use validate::{CourseBody, Diagnostic, Report, Severity, bodies, validate};
