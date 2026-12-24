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

/// Something that the specification and the code both say, and say in another way. The specification changes first and
/// alone, so it stops only the change of the code that touches it (FLU-1.2, FLU-3.3).
pub(crate) struct Difference {
    pub(crate) finding: Finding,
    /// Whether the change gave the code what it says.
    pub(crate) touched: bool,
}
