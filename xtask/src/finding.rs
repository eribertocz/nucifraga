//! What a check finds.

use std::fmt;

/// A rule that is broken, where, and why.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Finding {
    rule: &'static str,
    place: String,
    reason: String,
}

impl Finding {
    pub(crate) fn new(
        rule: &'static str,
        place: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            rule,
            place: place.into(),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {} ({})", self.place, self.reason, self.rule)
    }
}
