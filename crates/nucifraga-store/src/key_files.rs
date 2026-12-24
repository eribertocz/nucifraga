//! The files of the keys that an administrator keeps outside the storage (FMT-5.5).

use std::io::{self, ErrorKind};
use std::path::Path;

use nucifraga_ports::Randomness;

use crate::Disk;
use crate::begin::above;
use crate::cipher::InstallationKey;
use crate::files::found;

/// That of `storage.key`, and that of `audit.signing_key`.
const NAMES: [&str; 2] = ["storage.key", "audit.key"];

/// Makes the two keys in a folder, which is made if the one above exists. Only their owner reads them. After a failure none
/// of the two is there.
///
/// # Errors
///
/// The disk refuses it, or there are no random bytes; with `AlreadyExists`, there is already one of the two, and nothing was
/// written.
pub fn new_key_files(
    folder: &Path,
    disk: &dyn Disk,
    randomness: &dyn Randomness,
) -> io::Result<()> {
    let places = NAMES.map(|name| folder.join(name));
    for place in &places {
        if found(disk.look(place))?.is_some() {
            return Err(ErrorKind::AlreadyExists.into());
        }
    }
    make_folder(folder, disk)?;
    let mut made = Vec::new();
    let ended = places.iter().try_for_each(|place| {
        let key = InstallationKey::new(randomness);
        let key = key.map_err(|_| io::Error::other("the system gives no random bytes"))?;
        let created = disk.create(place, &key.file());
        // One that somebody else has just made is not ours.
        if !matches!(&created, Err(taken) if taken.kind() == ErrorKind::AlreadyExists) {
            made.push(place);
        }
        disk.flush(created?)
    });
    let ended = ended.and_then(|()| disk.flush_folder(folder));
    if ended.is_err() {
        // The reason goes first.
        for place in made {
            disk.remove(place).unwrap_or_default();
        }
    }
    ended
}

fn make_folder(folder: &Path, disk: &dyn Disk) -> io::Result<()> {
    match disk.make_folder(folder) {
        Err(made) if made.kind() == ErrorKind::AlreadyExists => Ok(()),
        made => {
            made?;
            above(folder).map_or(Ok(()), |above| disk.flush_folder(&above))
        }
    }
}
