//! A log that a test reads.

use std::sync::{Arc, Mutex};

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::doubles::FixedClock;
use tracing::subscriber::DefaultGuard;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::Registry;

use crate::serve::log::{Form, Lines};

/// What was said in this thread since it began.
pub(super) struct Heard {
    lines: Arc<Mutex<Vec<String>>>,
    _guard: DefaultGuard,
}

impl Heard {
    pub(super) fn begin() -> Self {
        let lines = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&lines);
        let now = UtcInstant::ours("2026-12-23T10:00:00.000Z").unwrap();
        let log = Lines {
            form: Arc::new(Form {
                clock: Box::new(FixedClock::at(now)),
                replica: "r1".to_owned(),
            }),
            write: move |line: &str| kept.lock().unwrap().push(line.to_owned()),
        };
        Self {
            lines,
            _guard: tracing::subscriber::set_default(Registry::default().with(log)),
        }
    }

    /// The lines since the last time that somebody asked.
    pub(super) fn lines(&self) -> Vec<String> {
        std::mem::take(&mut self.lines.lock().unwrap())
    }
}
