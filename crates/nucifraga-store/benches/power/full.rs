//! A disk without space (STO-1.10): what each system says when it is full, and that it gives back what is released.

use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::Path;

use nucifraga_ports::Room;
use nucifraga_store::SystemDisk;

use super::storage;
use super::volume::Volume;
use crate::Outcome;

const RESERVE: usize = 8 << 20;
/// More than what a full file system still finds among its own things.
const LARGE: usize = 1 << 20;

pub(crate) fn only_the_last_acts(work: &Path) -> Outcome<()> {
    let volume = Volume::create(work)?;
    let directory = storage::open(volume.folder(), SystemDisk, RESERVE)?;
    let reserve = volume.folder().join("storage").join("reserve");
    storage::append(&directory, 0, 0, Room::Common)?;
    fill(&volume.folder().join("of somebody else"))?;

    let keep = |room| {
        directory
            .keep(&storage::stream(0)?, room, &vec![1; LARGE])
            .map_err(|failure| format!("{failure:?}").into())
    };
    let common: Outcome<_> = keep(Room::Common);
    if common.is_ok() || reserve.exists() {
        return Err("a full disk took what is not of the last acts".into());
    }
    if storage::append(&directory, 0, 1, Room::Common).is_ok() {
        return Err("the space of the last acts was taken by another one".into());
    }
    let last: Outcome<_> = keep(Room::LastActs);
    last?;
    storage::append(&directory, 0, 1, Room::LastActs)?;
    drop(directory);
    volume.close()
}

/// Takes all the space.
fn fill(path: &Path) -> Outcome<()> {
    let mut file = File::create(path)?;
    for part in [LARGE, 4096] {
        let part = vec![1; part];
        loop {
            match file.write_all(&part).and_then(|()| file.sync_all()) {
                Ok(()) => {}
                Err(full) if full.kind() == ErrorKind::StorageFull => break,
                Err(failure) => return Err(failure.into()),
            }
        }
    }
    Ok(())
}
