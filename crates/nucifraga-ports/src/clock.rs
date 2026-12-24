//! The time.

use nucifraga_contracts::UtcInstant;

/// Says which instant it is.
pub trait Clock: Send + Sync {
    /// The present instant.
    fn now(&self) -> UtcInstant;
}
