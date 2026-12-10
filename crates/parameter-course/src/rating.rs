//! The four ratings a question ends in. A component reports one with
//! `submit(rating)`, and the built-in checks give one. They are FSRS's four,
//! with FSRS's numbers, so a study tool can treat an answer as a review.

use serde::{Deserialize, Serialize};

/// The four ratings. `Again` is a miss. The other three are a recall,
/// and say how hard it was.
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
