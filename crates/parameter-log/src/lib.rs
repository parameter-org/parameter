//! The attempt log, Attempt log 2: one JSON object per line, one line per
//! answered question, with its result. It is the learner's record, kept
//! apart from the course, and it is what lets a learner move between players.
//!
//! This crate reads and appends a log, and joins its lines to a course as it
//! is now, following the course's `parameter.lock` when topics have moved.
//! What a player does with the joined attempts, such as scheduling reviews,
//! is the player's own.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use parameter_course::{Course, Error};
use serde::{Deserialize, Serialize};

/// How hard an answer felt, when the player asked the learner. A question
/// never says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Hard,
    Easy,
}

/// One answered question: when, which question, and the result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Attempt {
    pub at: u64,
    /// The question's name when it was answered.
    pub question: String,
    /// From 0 to 1.
    pub score: f64,
    /// Whether the score reached the question's pass mark when it was
    /// answered.
    pub passed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<String>,
    /// Seconds from the question being shown to its answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Effort>,
}

fn err(message: impl Into<String>) -> Error {
    Error::new(message)
}

/// Every attempt in the log, in file order. A missing file is an empty log,
/// and a last line with no newline is a write that did not finish.
pub fn read(path: &Path) -> Result<Vec<Attempt>, Error> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path).map_err(|error| err(error.to_string()))?;
    let complete = text.ends_with('\n') || text.is_empty();
    let mut lines = text.lines().collect::<Vec<_>>();
    if !complete {
        lines.pop();
    }
    let mut attempts = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let attempt = serde_json::from_str::<Attempt>(line)
            .map_err(|error| err(format!("attempt log line {} is not an attempt: {error}", index + 1)))?;
        if !(0.0..=1.0).contains(&attempt.score) {
            return Err(err(format!(
                "attempt log line {} has a score of {}, and a score is from 0 to 1",
                index + 1,
                attempt.score
            )));
        }
        if attempt
            .duration
            .is_some_and(|seconds| seconds.is_nan() || seconds < 0.0)
        {
            return Err(err(format!("attempt log line {} has a negative duration", index + 1)));
        }
        attempts.push(attempt);
    }
    Ok(attempts)
}

/// Add one line to the log, and wait until it is on disk.
pub fn append(path: &Path, attempt: &Attempt) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| err(error.to_string()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|error| err(error.to_string()))?;
    let encoded = serde_json::to_string(attempt).map_err(|error| err(error.to_string()))?;
    writeln!(file, "{encoded}").map_err(|error| err(error.to_string()))?;
    file.sync_all().map_err(|error| err(error.to_string()))?;
    Ok(())
}

/// The log's attempts, each joined to the questions it is about in the course
/// as it is now. A line can join several questions, when its topic was
/// split, and none, when its topic is gone; it stays in the file either way.
pub fn join(course: &Course, attempts: Vec<Attempt>) -> Vec<Attempt> {
    let mut joined = Vec::new();
    for attempt in attempts {
        for question in resolve(course, &attempt.question) {
            joined.push(Attempt {
                question,
                ..attempt.clone()
            });
        }
    }
    joined
}

/// The questions of the course now that a logged question's name stands for.
///
/// A question that is still there is itself. Otherwise the line's topic is
/// the longest start of the name that is a topic, now or in the course's
/// history; it is followed to the topics it stands for now, and the line
/// joins the question with the same name under each, or that topic's first
/// question when there is none.
pub fn resolve(course: &Course, logged: &str) -> Vec<String> {
    if course.questions.contains_key(logged) {
        return vec![logged.to_string()];
    }
    let Some((topic, rest)) = logged.rmatch_indices('/').find_map(|(at, _)| {
        let topic = &logged[..at];
        (course.question_order.contains_key(topic) || course.history.knows(topic)).then_some((topic, &logged[at + 1..]))
    }) else {
        return Vec::new();
    };
    let current: BTreeSet<String> = course.topics.keys().cloned().collect();
    course
        .history
        .resolve(topic, &current)
        .into_iter()
        .filter_map(|topic| {
            let moved = format!("{topic}/{rest}");
            if course.questions.contains_key(&moved) {
                Some(moved)
            } else {
                course.question_order.get(&topic)?.first().cloned()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_reads_back_as_it_was_written() {
        let path = std::env::temp_dir().join(format!("parameter-log-{}.jsonl", std::process::id()));
        let _ = fs::remove_file(&path);
        let attempt = Attempt {
            at: 1,
            question: "a/q".into(),
            score: 0.7,
            passed: true,
            response: Some("-5".into()),
            duration: Some(4.5),
            effort: Some(Effort::Hard),
        };
        append(&path, &attempt).unwrap();
        assert_eq!(read(&path).unwrap(), vec![attempt]);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn a_line_outside_the_rules_is_refused() {
        let path = std::env::temp_dir().join(format!("parameter-log-bad-{}.jsonl", std::process::id()));
        for line in [
            r#"{"at":1,"question":"a/q","score":1.5,"passed":true}"#,
            r#"{"at":1,"question":"a/q","score":1,"passed":true,"duration":-1}"#,
            r#"{"at":1,"question":"a/q","score":1,"passed":true,"effort":"medium"}"#,
            r#"{"at":1,"question":"a/q","score":1}"#,
        ] {
            fs::write(&path, format!("{line}\n")).unwrap();
            assert!(read(&path).is_err(), "{line}");
        }
        let _ = fs::remove_file(&path);
    }
}
