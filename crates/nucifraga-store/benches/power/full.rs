//! A disk without room (STO-1.10): what each system says when it is full, and that it gives back what is released.

use std::fs::File;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use nucifraga_ports::{Room, Store};
use nucifraga_store::{Directory, ReserveSize, SystemDisk};

use super::storage;
use super::volume::Volume;
use crate::Outcome;

const RESERVE: ReserveSize = ReserveSize {
    bytes: 8 << 20,
    files: 100,
    last_files: 16,
    last_bytes: 64 << 10,
};
/// The stream that is deleted when the disk has just been filled.
const OTHER: usize = 9_999;
/// More than what a full file system still finds among its own things.
const LARGE: usize = 1 << 20;

/// A disk without space on every system, and on Linux one that has space and no more files.
pub(crate) fn only_the_last_acts(work: &Path) -> Outcome<()> {
    try_on(&Volume::create(work)?, take_the_space)?;
    #[cfg(target_os = "linux")]
    try_on(&Volume::with_few_files(work)?, take_the_files)?;
    Ok(())
}

fn try_on(volume: &Volume, fill: fn(&Path) -> io::Result<()>) -> Outcome<()> {
    let open = || storage::open(volume.folder(), SystemDisk, RESERVE);
    let directory = open()?;
    storage::append(&directory, 0, 0, Room::Common)?;
    storage::append(&directory, OTHER, 0, Room::Common)?;
    let filled = fill(volume.folder());
    if !filled.is_err_and(|failure| failure.kind() == ErrorKind::StorageFull) {
        return Err("this disk is not full".into());
    }

    let stream = storage::stream(0)?;
    let keep = |room| storage::keep(&directory, &stream, room, &vec![1; LARGE]);
    if keep(Room::Common).is_ok() {
        return Err("a full disk took something large that is not of the last acts".into());
    }
    // Something small may still have a place: NTFS keeps it in the table of its files. Then it has to be there.
    let after = match storage::append(&directory, 0, 1, Room::Common) {
        Ok(()) => 2,
        Err(_) => 1,
    };
    println!("the full disk has {after} events of 2");
    storage::has_events(&directory, 0, after)?;
    // Before anything is released, because some systems may need room to take something away.
    let deleted = directory.delete(&storage::stream(OTHER)?);
    deleted.map_err(|failure| format!("{failure:?}"))?;
    keep(Room::LastActs).map_err(|failure| format!("{failure:?}"))?;
    if volume.folder().join("storage/reserve/space").exists() {
        return Err("the last acts did not release the reserve".into());
    }
    // Now there is room, but it is not for this. That the same event is written as a last act shows why it was refused.
    if storage::append(&directory, 0, after, Room::Common).is_ok() {
        return Err("a released reserve took something small that is not of the last acts".into());
    }
    storage::append(&directory, 0, after, Room::LastActs)?;
    // Until the last acts have no more room either.
    let mut streams = 1;
    while storage::append(&directory, streams, 0, Room::LastActs).is_ok() {
        streams = streams.saturating_add(1);
        if keep_one(&directory, streams).is_err() {
            break;
        }
    }
    if streams == 1 {
        return Err("the last acts have no room in a new stream".into());
    }
    drop(directory);

    let directory = open()?;
    let deleted = directory.delete(&storage::stream(1)?);
    deleted.map_err(|failure| format!("{failure:?}"))?;
    drop(directory);
    volume.close()
}

/// A large thing in a stream of its own.
fn keep_one(directory: &Directory, place: usize) -> Outcome<()> {
    let content = vec![1; LARGE];
    let kept = storage::keep(
        directory,
        &storage::stream(place)?,
        Room::LastActs,
        &content,
    );
    kept.map_err(|failure| format!("{failure:?}").into())
}

/// It ends when there is no more.
fn take_the_space(folder: &Path) -> io::Result<()> {
    let mut file = File::create(folder.join("of somebody else"))?;
    let mut part = vec![1; LARGE];
    loop {
        match file.write_all(&part).and_then(|()| file.sync_all()) {
            Err(full) if full.kind() == ErrorKind::StorageFull && part.len() > 4096 => {
                part.truncate(4096);
            }
            written => written?,
        }
    }
}

/// The same, of files.
#[cfg(target_os = "linux")]
fn take_the_files(folder: &Path) -> io::Result<()> {
    for number in 0_u32.. {
        File::create(folder.join(number.to_string()))?;
    }
    Ok(())
}
