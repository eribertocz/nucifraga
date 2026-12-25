//! Several flushes at once, because a disk that takes long for one takes little more for some (STO-4.1).

use std::io;
use std::sync::{Mutex, PoisonError};
use std::thread::{self, Builder};

/// How many are asked for at the same time.
pub(crate) const AT_ONCE: usize = 8;

/// Does the same with each thing, in any order, and answers when all that began have ended. Whoever calls does it too, so that
/// without more threads it is only slower. After one that fails no other begins.
///
/// # Errors
///
/// That of one of them. The others may have been done or not.
pub(crate) fn at_once<T: Send>(
    things: Vec<T>,
    act: impl Fn(T) -> io::Result<()> + Sync,
) -> io::Result<()> {
    let others = AT_ONCE.min(things.len()).saturating_sub(1);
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
            all.and(ended.unwrap_or_else(|_| Err(io::Error::other("one did not end"))))
        })
    })
}
