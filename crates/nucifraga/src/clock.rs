//! The clock of the computer.

use jiff::Timestamp;
use nucifraga_contracts::UtcInstant;
use nucifraga_ports::Clock;

/// It never goes further than the years of four digits: beyond them, it stays in the instant when it was made.
#[derive(Clone, Debug)]
pub(crate) struct SystemClock(UtcInstant);

impl SystemClock {
    /// Nothing, if the computer says a year that an instant does not admit.
    pub(crate) fn new() -> Option<Self> {
        now().map(Self)
    }
}

impl Clock for SystemClock {
    fn now(&self) -> UtcInstant {
        now().unwrap_or_else(|| self.0.clone())
    }
}

fn now() -> Option<UtcInstant> {
    let now = Timestamp::now().strftime("%Y-%m-%dT%H:%M:%S%.3fZ");
    UtcInstant::ours(&now.to_string()).ok()
}
