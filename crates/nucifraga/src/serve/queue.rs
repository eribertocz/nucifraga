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
    /// How many those are of whom the line that is being written tells.
    telling: usize,
    /// Whether the last one was refused, whole or half written. Then nobody is told until another one is written.
    is_refused: bool,
    /// Whether somebody writes one now.
    is_writing: bool,
}

/// What there is to do.
enum Next {
    Write(String),
    /// So many lines were lost, and there is room again to say it.
    Tell(usize),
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
                telling: 0,
                is_refused: false,
                is_writing: false,
            }),
            changed: Condvar::new(),
        }
    }

    /// Leaves a line to be written. If there is no room for it, the one before it is lost and counted, because what is said last
    /// is worth the most: how it ended.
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

    /// Writes what comes, for ever, in the order in which it was said. Of what was lost, `tell` is told how much when those
    /// before it have been written. What is refused is lost, and what follows it begins on a line of its own.
    pub(super) fn write(
        &self,
        write: impl Fn(&str) -> io::Result<()>,
        tell: impl Fn(usize),
    ) -> Infallible {
        loop {
            match self.next() {
                Next::Write(line) if self.state().is_refused => {
                    self.wrote(&write(&format!("\n{line}")));
                }
                Next::Write(line) => self.wrote(&write(&line)),
                Next::Tell(lost) => tell(lost),
            }
        }
    }

    fn wrote(&self, written: &io::Result<()>) {
        let mut state = self.state();
        let telling = std::mem::take(&mut state.telling);
        state.is_refused = written.is_err();
        if state.is_refused {
            // The line that tells of others is not one of them.
            state.lost = state.lost.saturating_add(telling.max(1));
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
                Some(line) => Some(Next::Write(line)),
                None if state.has_to_tell() => {
                    state.telling = std::mem::take(&mut state.lost);
                    Some(Next::Tell(state.telling))
                }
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
