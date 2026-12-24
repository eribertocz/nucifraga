//! Whole numbers, the only ones that a document has (FMT-1.2).

use crate::{Json, Refusal, Shape};

/// 2^53 - 1: beyond it, not every reader of JSON keeps a number exact.
const LARGEST: i64 = 9_007_199_254_740_991;

/// A whole number between two limits, both included.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Whole<const LEAST: i64, const MOST: i64>(i64);

/// Any number that a document may have.
pub type Integer = Whole<{ -LARGEST }, LARGEST>;

impl<const LEAST: i64, const MOST: i64> Whole<LEAST, MOST> {
    const EXACT: () = assert!(
        LEAST >= -LARGEST && MOST <= LARGEST,
        "a document has no such number"
    );

    /// # Errors
    ///
    /// The number is out of the limits.
    pub fn new(number: i64) -> Result<Self, Refusal> {
        let () = Self::EXACT;
        if number < LEAST {
            Err(Refusal::here("minimum"))
        } else if number > MOST {
            Err(Refusal::here("maximum"))
        } else {
            Ok(Self(number))
        }
    }

    /// The number.
    pub fn get(self) -> i64 {
        self.0
    }
}

impl<const LEAST: i64, const MOST: i64> Shape for Whole<LEAST, MOST> {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        match json {
            Json::Number(number) => Self::new(number.0),
            _ => Err(Refusal::here("type")),
        }
    }

    fn to_json(&self) -> Json {
        Json::Number(Whole(self.0))
    }
}
