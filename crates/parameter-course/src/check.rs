//! How a question is graded: the course format, section 6.
//!
//! An answer ends in a **result**: a score from 0 to 1, and whether it
//! passed, which is whether the score reached the question's `pass` mark. The
//! check says what it saw, and nothing about memory: what a player does
//! with a result is its own. A typed answer is compared the way
//! [`crate::parse::equivalent`] says.

use crate::error::{Error, err};
use crate::parse::{Check, equivalent};

/// What the learner gave.
#[derive(Debug, Clone, Default)]
pub struct Answer {
    /// What they typed, for `<Input>`.
    pub text: Option<String>,
    /// The option they picked, for `<Choice>`: its place among the options,
    /// from 0.
    pub choice: Option<usize>,
    /// A score from 0 to 1, for a component of the course's own.
    pub score: Option<f64>,
    /// What a component says the learner did.
    pub response: Option<String>,
}

/// An answer, graded.
#[derive(Debug, Clone, PartialEq)]
pub struct Graded {
    /// From 0 to 1.
    pub score: f64,
    /// Whether the score reached the question's pass mark.
    pub passed: bool,
    /// What the learner gave, as text, for the log.
    pub response: Option<String>,
    /// Whether it was right, when the check can tell.
    pub correct: Option<bool>,
    /// The right answer, as plain text, to show beside the learner's.
    pub answer: Option<String>,
}

impl Check {
    /// Grade `answer`. `pass` is the question's pass mark.
    pub fn grade(&self, answer: &Answer, pass: f64) -> Result<Graded, Error> {
        // A check that can only tell right from wrong scores 0 or 1, and a
        // pass mark is above 0, so a right answer passes and a wrong one does not.
        let marked = |correct: bool, response: String, shown: Option<String>| Graded {
            score: if correct { 1.0 } else { 0.0 },
            passed: correct,
            response: Some(response),
            correct: Some(correct),
            answer: shown,
        };
        match self {
            Check::Input { accept } => {
                let text = answer
                    .text
                    .as_deref()
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .ok_or_else(|| err("write an answer first"))?;
                let correct = accept.iter().any(|expected| equivalent(text, expected));
                Ok(marked(correct, text.to_string(), self.answer_text()))
            }
            Check::Choice { options, correct } => {
                let picked = answer.choice.ok_or_else(|| err("choose an answer first"))?;
                let text = options
                    .get(picked)
                    .ok_or_else(|| err(format!("there is no option {picked}")))?;
                Ok(marked(picked == *correct, text.clone(), self.answer_text()))
            }
            Check::Custom => {
                let score = answer.score.ok_or_else(|| err("the question did not report a score"))?;
                if !(0.0..=1.0).contains(&score) {
                    return Err(err(format!("a score is from 0 to 1, and this is {score}")));
                }
                Ok(Graded {
                    score,
                    passed: score >= pass,
                    response: answer.response.clone(),
                    correct: None,
                    answer: None,
                })
            }
        }
    }

    /// The right answer, as plain text, to show on a reveal: the correct
    /// option, or the first accepted answer.
    pub fn answer_text(&self) -> Option<String> {
        match self {
            Check::Input { accept } => accept.first().cloned(),
            Check::Choice { options, correct } => options.get(*correct).cloned(),
            Check::Custom => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_scores_what_it_saw_and_the_pass_mark_decides() {
        let input = Check::Input {
            accept: vec!["x = 4".into()],
        };
        let typed = |text: &str| Answer {
            text: Some(text.into()),
            ..Answer::default()
        };
        let right = input.grade(&typed(" X = 4 "), 1.0).unwrap();
        assert_eq!((right.score, right.passed), (1.0, true));
        assert_eq!(right.response.as_deref(), Some("X = 4"));
        assert!(!input.grade(&typed("4"), 1.0).unwrap().passed);
        assert!(input.grade(&typed("  "), 1.0).is_err());

        let choice = Check::Choice {
            options: vec!["5".into(), "-5".into()],
            correct: 1,
        };
        let picked = |n: usize| Answer {
            choice: Some(n),
            ..Answer::default()
        };
        let right = choice.grade(&picked(1), 1.0).unwrap();
        assert_eq!((right.passed, right.response.as_deref()), (true, Some("-5")));
        assert!(!choice.grade(&picked(0), 1.0).unwrap().passed);
        assert!(choice.grade(&picked(2), 1.0).is_err());

        let custom = Check::Custom;
        let partly = Answer {
            score: Some(0.7),
            response: Some("three of four".into()),
            ..Answer::default()
        };
        assert!(!custom.grade(&partly, 1.0).unwrap().passed);
        assert!(custom.grade(&partly, 0.6).unwrap().passed);
        assert!(custom.grade(&Answer::default(), 1.0).is_err());
        let too_much = Answer {
            score: Some(1.5),
            ..Answer::default()
        };
        assert!(custom.grade(&too_much, 1.0).is_err());
    }
}
