//! What a question's check means: given an answer, the rating it earns.
//!
//! This is part of the course, because an author has to know it to write a
//! question. `accept` is compared the way [`crate::parse::equivalent`] says,
//! a right answer is Good and a wrong one is Again, and a `self` or `custom`
//! question takes the rating it is given.

use crate::error::{Error, err};
use crate::parse::{Check, equivalent};
use crate::rating::Rating;

/// What the learner gave.
#[derive(Debug, Clone, Default)]
pub struct Answer {
    pub text: Option<String>,
    pub choice: Option<String>,
    /// A rating, when the person or a component gave one.
    pub rating: Option<Rating>,
}

/// An answer, graded.
#[derive(Debug, Clone, PartialEq)]
pub struct Graded {
    /// `None` while the person still has to rate their own answer.
    pub rating: Option<Rating>,
    /// Whether it was right, when the check can tell.
    pub correct: Option<bool>,
    /// What to show beside the answer: the accepted answer or the criterion.
    pub criterion: Option<String>,
}

impl Check {
    pub fn grade(&self, answer: &Answer) -> Result<Graded, Error> {
        // A check can tell right from wrong and nothing finer, so a right
        // answer is Good and a wrong one is Again.
        let marked = |correct: bool, shown: String| Graded {
            rating: Some(if correct { Rating::Good } else { Rating::Again }),
            correct: Some(correct),
            criterion: Some(shown),
        };
        let written = |value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_string)
        };
        match self {
            Check::Exact { accept } => {
                let text = written(&answer.text).ok_or_else(|| err("write an answer first"))?;
                let correct = accept.iter().any(|expected| equivalent(&text, expected));
                Ok(marked(correct, accept.join("\n")))
            }
            Check::Choice {
                choices: _,
                answer: right,
            } => {
                let choice = written(&answer.choice).ok_or_else(|| err("choose an answer first"))?;
                Ok(marked(equivalent(&choice, right), right.clone()))
            }
            Check::SelfRate { criterion } => {
                if answer.rating.is_none() && written(&answer.text).is_none() {
                    return Err(err("write an answer first"));
                }
                Ok(Graded {
                    rating: answer.rating,
                    correct: None,
                    criterion: Some(criterion.clone()),
                })
            }
            Check::Custom => {
                let rating = answer
                    .rating
                    .ok_or_else(|| err("the question did not report a rating"))?;
                Ok(Graded {
                    rating: Some(rating),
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
    fn a_right_answer_is_good_and_a_wrong_one_is_again() {
        let exact = Check::Exact {
            accept: vec!["x = 4".into()],
        };
        let typed = |text: &str| Answer {
            text: Some(text.into()),
            rating: Some(Rating::Easy),
            ..Answer::default()
        };
        // A rating given with an exact answer is ignored.
        assert_eq!(exact.grade(&typed("4")).unwrap().rating, Some(Rating::Good));
        assert_eq!(exact.grade(&typed("5")).unwrap().rating, Some(Rating::Again));
        assert!(exact.grade(&typed("  ")).is_err());
        let custom = Check::Custom;
        assert!(custom.grade(&Answer::default()).is_err());
        let rated = Answer {
            rating: Some(Rating::Hard),
            ..Answer::default()
        };
        assert_eq!(custom.grade(&rated).unwrap().rating, Some(Rating::Hard));
        assert_eq!(custom.answer_text(), None);
    }
}
