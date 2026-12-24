//! What stops a tool before it can answer.

use std::fmt;

/// A check that could not be made, with its place and its reason. It is never taken as a check that passed.
#[derive(Debug)]
pub(crate) struct Problem {
    place: String,
    reason: String,
}

impl Problem {
    pub(crate) fn new(place: impl Into<String>, reason: impl fmt::Display) -> Self {
        Self {
            place: place.into(),
            reason: reason.to_string(),
        }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.place, self.reason)
    }
}
