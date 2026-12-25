//! The lines of the log that wait for whoever writes them. Whoever says something never waits (OPS-2.3): nobody may be reading
//! the log, and then writing does not end.

use std::collections::VecDeque;
use std::convert::Infallible;
use std::io;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The most lines that wait.
const MOST: usize = 1_000;

pub(super) struct Queue {
    state: Mutex<State>,
    changed: Condvar,
}

struct State {
    lines: VecDeque<String>,
    /// How many did not fit, or were refused, since somebody was told of them.
    lost: usize,
    /// Whether the last one was refused, whole or half written. Then nobody is told until another one is written.
    is_refused: bool,
    /// Whether somebody writes one now.
    is_writing: bool,
}

/// What follows.
enum Next {
    Line(String),
    /// So many were lost, and there is room again to say it.
    Lost(usize),
}

impl State {
    fn has_to_tell(&self) -> bool {
        self.lost > 0 && !self.is_refused
    }
}

impl Queue {
    pub(super) fn new() -> Self {
        Self {
            state: Mutex::new(State {
                lines: VecDeque::with_capacity(MOST),
                lost: 0,
                is_refused: false,
                is_writing: false,
            }),
            changed: Condvar::new(),
        }
    }

    /// Leaves a line to be written. If there is no room for it, the one before it is lost and counted, because what is said
    /// last is worth the most: how it ended.
    pub(super) fn push(&self, line: &str) {
        let mut state = self.state();
        if state.lines.len() >= MOST {
            state.lines.pop_back();
            state.lost = state.lost.saturating_add(1);
        }
        state.lines.push_back(line.to_owned());
        drop(state);
        self.changed.notify_all();
    }

    /// Writes what comes, for ever, in the order in which it was said. Of what was lost, `told` gives the line that says how much,
    /// which goes when those before it have been written. What is refused is lost, and what follows it begins on a line of its
    /// own.
    pub(super) fn write(
        &self,
        write: impl Fn(&str) -> io::Result<()>,
        told: impl Fn(usize) -> String,
    ) -> Infallible {
        loop {
            // The line, and how many are lost with it.
            let (mut line, count) = match self.next() {
                Next::Line(line) => (line, 1),
                Next::Lost(count) => (told(count), count),
            };
            if self.state().is_refused {
                line.insert(0, '\n');
            }
            let is_refused = write(&line).is_err();
            let mut state = self.state();
            state.is_refused = is_refused;
            if is_refused {
                state.lost = state.lost.saturating_add(count);
            }
        }
    }

    /// Waits until everything is written, but no more than this.
    pub(super) fn finish(&self, longest: Duration) {
        let is_busy =
            |state: &mut State| state.is_writing || state.has_to_tell() || !state.lines.is_empty();
        let waited = self
            .changed
            .wait_timeout_while(self.state(), longest, is_busy);
        // Whoever does not read it in this time will not have it.
        waited.map(drop).unwrap_or_default();
    }

    /// The one before is done, and this is what follows. It waits for it.
    fn next(&self) -> Next {
        let mut state = self.state();
        state.is_writing = false;
        self.changed.notify_all();
        loop {
            let next = match state.lines.pop_front() {
                Some(line) => Some(Next::Line(line)),
                None if state.has_to_tell() => Some(Next::Lost(std::mem::take(&mut state.lost))),
                None => None,
            };
            if let Some(next) = next {
                state.is_writing = true;
                return next;
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
