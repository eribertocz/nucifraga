//! Several flushes at once, because a disk that takes long for one takes little more for some (STO-4.1).

use std::io;
use std::sync::{Mutex, PoisonError};
use std::thread::{self, Builder};

use crate::files::STORAGE;
use crate::refusal::{Refused, at};

/// How many are asked for at the same time (STO-4.1), as the trial of #69 measured. On macOS 8 made a copy faster, almost
/// twice on Intel, and more than 8 gained little. On Windows any number made it slower than one by one, on a fast disk and
/// on a slow one.
pub(crate) const fn flushes_at_once() -> usize {
    if cfg!(windows) { 1 } else { 8 }
}

/// Does the same with each thing, in any order and with so many at once, and answers when all that began have ended. Whoever
/// calls does it too, so that without more threads it is only slower. After one that fails no other begins.
///
/// # Errors
///
/// That of one of them. The others may have been done or not.
pub(crate) fn at_once<T: Send>(
    count: usize,
    things: Vec<T>,
    act: impl Fn(T) -> Result<(), Refused> + Sync,
) -> Result<(), Refused> {
    let others = count.min(things.len()).saturating_sub(1);
    let things = Mutex::new(things.into_iter());
    let left = || things.lock().unwrap_or_else(PoisonError::into_inner);
    let next = || left().next();
    let work = || {
        while let Some(thing) = next() {
            if let Err(failure) = act(thing) {
                left().by_ref().for_each(drop);
                return Err(failure);
            }
        }
        Ok(())
    };
    thread::scope(|scope| {
        let others = (0..others).map_while(|_| Builder::new().spawn_scoped(scope, work).ok());
        let others: Vec<_> = others.collect();
        let mine = work();
        others.into_iter().fold(mine, |all, other| {
            let ended = other.join();
            let not_ended = |_| Err(at(STORAGE)(io::Error::other("one did not end")));
            all.and(ended.unwrap_or_else(not_ended))
        })
    })
}
