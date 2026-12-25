//! That the system lets nobody else in is told once, however many times it refuses.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::voice::Voice;

/// Without a refusal in this time, it works again, and the next one is told.
const WORKS_AGAIN: Duration = Duration::from_secs(60);

pub(super) struct Crowd {
    voice: Arc<Voice>,
    /// When it was refused last.
    last: Mutex<Option<Instant>>,
}

impl Crowd {
    pub(super) fn new(voice: Arc<Voice>) -> Self {
        Self {
            voice,
            last: Mutex::default(),
        }
    }

    /// The system has just refused somebody.
    pub(super) fn refused(&self) {
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if last.is_none_or(|last| last.elapsed() >= WORKS_AGAIN) {
            self.voice.crowded();
        }
        *last = Some(Instant::now());
    }
}
