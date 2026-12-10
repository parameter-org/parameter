//! What a question's check observes: Course format 5, section 6.
//!
//! An answer ends in a **result**: a score from 0 to 1, and whether it
//! passed, which is whether the score reached the question's `pass` mark. The
//! check says what it saw, and nothing about memory: what a study tool does
//! with a result is the tool's. `accept` is compared the way
//! [`crate::parse::equivalent`] says.

use serde::{Deserialize, Serialize};

use crate::error::{Error, err};
use crate::parse::{Check, equivalent};

/// How hard an answer felt, when the learner or a component says so. A
/// result without it says nothing about effort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum Effort {
    Hard,
    Easy,
}

/// What the learner gave.
#[derive(Debug, Clone, Default)]
pub struct Answer {
    /// What they typed: an `exact` answer, or a `self` answer.
    pub text: Option<String>,
    /// The choice they picked, for `choice`.
    pub choice: Option<String>,
    /// A score from 0 to 1: the learner's judgment for `self`, or a
    /// component's for `custom`.
    pub score: Option<f64>,
    /// What a component says the learner did, for `custom`.
    pub response: Option<String>,
}

/// An answer, graded.
#[derive(Debug, Clone, PartialEq)]
pub struct Graded {
    /// From 0 to 1. `None` while a `self` answer waits for the learner's
    /// judgment.
    pub score: Option<f64>,
    /// Whether the score reached the question's pass mark.
    pub passed: Option<bool>,
    /// What the learner gave, as text, for the record.
    pub response: Option<String>,
    /// Whether it was right, when the check can tell.
    pub correct: Option<bool>,
    /// What to show beside the answer: the accepted answer or the criterion.
    pub criterion: Option<String>,
}

impl Check {
    /// Grade `answer`. `pass` is the question's pass mark.
    pub fn grade(&self, answer: &Answer, pass: f64) -> Result<Graded, Error> {
        let written = |value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_string)
        };
        // A check that can only tell right from wrong scores 0 or 1.
        let marked = |correct: bool, response: String, shown: String| Graded {
            score: Some(if correct { 1.0 } else { 0.0 }),
            // A pass mark is above 0, so a right answer passes and a wrong one does not.
            passed: Some(correct),
            response: Some(response),
            correct: Some(correct),
            criterion: Some(shown),
        };
        let scored = |score: f64| -> Result<f64, Error> {
            if (0.0..=1.0).contains(&score) {
                Ok(score)
            } else {
                Err(err(format!("a score is from 0 to 1, and this is {score}")))
            }
        };
        match self {
            Check::Exact { accept } => {
                let text = written(&answer.text).ok_or_else(|| err("write an answer first"))?;
                let correct = accept.iter().any(|expected| equivalent(&text, expected));
                Ok(marked(correct, text, accept.join("\n")))
            }
            Check::Choice {
                choices: _,
                answer: right,
            } => {
                let choice = written(&answer.choice).ok_or_else(|| err("choose an answer first"))?;
                let correct = equivalent(&choice, right);
                Ok(marked(correct, choice, right.clone()))
            }
            Check::SelfRate { criterion } => {
                let text = written(&answer.text);
                let score = match answer.score {
                    Some(score) => Some(scored(score)?),
                    None if text.is_some() => None,
                    None => return Err(err("write an answer first")),
                };
                Ok(Graded {
                    score,
                    passed: score.map(|score| score >= pass),
                    response: text,
                    correct: None,
                    criterion: Some(criterion.clone()),
                })
            }
            Check::Custom => {
                let score = scored(answer.score.ok_or_else(|| err("the question did not report a score"))?)?;
                Ok(Graded {
                    score: Some(score),
                    passed: Some(score >= pass),
                    response: answer.response.clone(),
                    correct: None,
                    criterion: None,
                })
            }
        }
    }

    /// The answer or the criterion, as plain text, to show on a reveal.
    pub fn answer_text(&self) -> Option<String> {
        match self {
            Check::Exact { accept } => Some(accept.join("\n")),
            Check::Choice { answer, .. } => Some(answer.clone()),
            Check::SelfRate { criterion } => Some(criterion.clone()),
            Check::Custom => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_scores_what_it_saw_and_the_pass_mark_decides() {
        let exact = Check::Exact {
            accept: vec!["x = 4".into()],
        };
        let typed = |text: &str| Answer {
            text: Some(text.into()),
            ..Answer::default()
        };
        let right = exact.grade(&typed("4"), 1.0).unwrap();
        assert_eq!((right.score, right.passed), (Some(1.0), Some(true)));
        assert_eq!(right.response.as_deref(), Some("4"));
        assert_eq!(exact.grade(&typed("5"), 1.0).unwrap().passed, Some(false));
        assert!(exact.grade(&typed("  "), 1.0).is_err());

        let custom = Check::Custom;
        let partly = Answer {
            score: Some(0.7),
            response: Some("three of four".into()),
            ..Answer::default()
        };
        assert_eq!(custom.grade(&partly, 1.0).unwrap().passed, Some(false));
        assert_eq!(custom.grade(&partly, 0.6).unwrap().passed, Some(true));
        assert!(custom.grade(&Answer::default(), 1.0).is_err());
        let too_much = Answer {
            score: Some(1.5),
            ..Answer::default()
        };
        assert!(custom.grade(&too_much, 1.0).is_err());
    }
}
