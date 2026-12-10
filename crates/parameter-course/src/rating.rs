//! The four outcomes an answer ends in: Course format 4, section 6. A
//! component reports one with `submit(rating)`, and the built-in checks give
//! one. They are the whole of what a question says about an answer. What a
//! study tool does with one is the tool's: a memory model can take the four as
//! its review grades, as FSRS and SM-2 style schedulers can directly, and a
//! tool that only knows right from wrong reads `Again` as wrong.

use serde::{Deserialize, Serialize};

/// The outcome of an answer. `Again` is a miss: wrong, or would not come.
/// The other three are a recall, and say how hard it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, type = "1 | 2 | 3 | 4"))]
#[serde(try_from = "u8", into = "u8")]
pub enum Rating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl Rating {
    /// True for every rating but `Again`.
    pub fn recalled(self) -> bool {
        self != Rating::Again
    }
}

impl TryFrom<u8> for Rating {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, String> {
        match value {
            1 => Ok(Rating::Again),
            2 => Ok(Rating::Hard),
            3 => Ok(Rating::Good),
            4 => Ok(Rating::Easy),
            other => Err(format!("a rating is 1, 2, 3, or 4, and this is {other}")),
        }
    }
}

impl From<Rating> for u8 {
    fn from(rating: Rating) -> u8 {
        rating as u8
    }
}
