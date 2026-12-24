use std::sync::{Mutex, PoisonError};

use nucifraga_contracts::UtcInstant;

use crate::Clock;

/// A clock that stays where it is put.
#[derive(Debug)]
pub struct FixedClock(Mutex<UtcInstant>);

impl FixedClock {
    /// It begins in this instant.
    pub fn at(instant: UtcInstant) -> Self {
        Self(Mutex::new(instant))
    }

    /// From now on, it is this instant.
    pub fn put(&self, instant: UtcInstant) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = instant;
    }
}

impl Clock for FixedClock {
    fn now(&self) -> UtcInstant {
        let instant = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        instant.clone()
    }
}
