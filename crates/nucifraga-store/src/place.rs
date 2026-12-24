//! How a file comes to be: whole and for ever, or not at all (STO-1.4).

use std::io::{self, ErrorKind};
use std::path::Path;

use nucifraga_ports::Randomness;

use crate::Disk;

/// What a file is called until it is whole. No reader looks at one of these.
const UNFINISHED: &str = ".tmp-";

/// What became of a file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Placed {
    /// It is on disk.
    New,
    /// Nothing was written: there was already one with that name.
    Taken,
}

/// Writes a file with a name that nobody has, in a folder that is on disk.
///
/// # Errors
///
/// The disk refuses it. It was not confirmed, although it may be there, and then it is whole.
pub fn place(
    disk: &dyn Disk,
    randomness: &dyn Randomness,
    (folder, name): (&Path, &str),
    content: &[u8],
) -> io::Result<Placed> {
    let unfinished = folder.join(unfinished_name(randomness)?);
    let written = disk
        .create(&unfinished, content)
        .and_then(|file| disk.flush(file));
    let linked = written.map(|()| disk.link(&unfinished, &folder.join(name)));
    // Also after a failure, of which the reason goes first: what is left is deleted at the next start.
    let removed = disk.remove(&unfinished);
    match linked? {
        Err(taken) if taken.kind() == ErrorKind::AlreadyExists => removed.map(|()| Placed::Taken),
        linked => {
            linked.and(removed)?;
            disk.flush_folder(folder).map(|()| Placed::New)
        }
    }
}

/// Makes what is missing of a folder of the storage, and leaves on disk all its names and those that lead to it. A process
/// that was killed may have left names that everybody sees and that a cut of the power would take.
///
/// # Errors
///
/// The disk refuses it.
pub fn settle(disk: &dyn Disk, storage: &Path, inside: &str) -> io::Result<()> {
    let mut folder = storage.to_owned();
    for name in inside.split('/') {
        let above = folder.clone();
        folder.push(name);
        match disk.make_folder(&folder) {
            Err(made) if made.kind() == ErrorKind::AlreadyExists => {}
            made => made?,
        }
        disk.flush_folder(&above)?;
    }
    disk.flush_folder(&folder)
}

fn unfinished_name(randomness: &dyn Randomness) -> io::Result<String> {
    let mut random = [0; 16];
    let filled = randomness.fill(&mut random);
    filled.map_err(|_| io::Error::other("the system gives no random bytes"))?;
    let digits = random.iter().map(|byte| format!("{byte:02x}"));
    let digits: String = digits.collect();
    Ok(format!("{UNFINISHED}{digits}"))
}
