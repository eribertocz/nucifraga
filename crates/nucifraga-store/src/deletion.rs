//! How a stream is deleted, so that nobody ever sees half of it (FMT-3.4).

use std::io::{self, ErrorKind};
use std::path::Path;

use nucifraga_contracts::Hash;
use nucifraga_ports::{StoreFailure, StreamName};

use crate::Directory;
use crate::Disk;
use crate::directory::State;
use crate::disk::Thing;
use crate::files::{Files, STORAGE, UNFINISHED, found};
use crate::layout::{self, GONE};
use crate::refusal::{Refused, at, refused};
use crate::room::Need;
use crate::shown_path::shown_name;

impl Directory {
    /// Deletes a stream whole, with its blobs, also if it is damaged. From when it begins, the stream does not exist for
    /// anybody. Its key is not of the stream: whoever deletes a thing destroys it before (FMT-3.4).
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the stream holds something that cannot be taken away: all the rest of it is. The
    /// deletion may have begun: whoever uses the stream next, or the next start, goes on with it.
    pub(crate) fn delete_stream(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<(), StoreFailure> {
        state.streams.forget_all(stream);
        let [events, blobs] = [layout::stream(stream), layout::blobs(stream)];
        let has = |folder: &str| self.files.has_folder(folder).map_err(refused(folder));
        // Where there are events the blobs are not looked at yet: if they cannot be reached, the events go all the same.
        let is_there = has(&events)? || has(&blobs)?;
        if !is_there {
            let settled = self.files.settle_missing(&events);
            return settled.map_err(refused(&events));
        }
        let marked = self.write(state, Need::Upkeep, &events, || {
            self.files.settle(&events)?;
            self.files.place(&events, GONE, b"")
        });
        // It may be there and not be on disk, and then what follows begins by flushing it.
        if !is_gone(&self.files, stream).is_ok_and(|is_gone| is_gone) {
            marked?;
        }
        self.end_deletion(state, stream)
    }

    /// Goes on with the deletion of a stream that has the mark `gone`. If something in it prevents ending it, it stays
    /// pending: whoever uses the stream next goes on with it, and until it ends nobody reads or writes there.
    ///
    /// # Errors
    ///
    /// Those of `delete_stream`.
    pub(crate) fn end_deletion(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<(), StoreFailure> {
        state.streams.forget_all(stream);
        state.streams.no_longer_reading(stream);
        self.upkeep(state, || self.delete_what_it_held(stream))
    }

    /// Deletes one blob of a stream, also if it is damaged.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    pub(crate) fn delete_stored_blob(
        &self,
        state: &mut State,
        stream: &StreamName,
        name: &Hash,
    ) -> Result<(), StoreFailure> {
        let blobs = layout::blobs(stream);
        self.upkeep(state, || {
            self.remove(&blobs, |one| one == name.as_str())?;
            let has_others = self.files.has_folder(&blobs).map_err(at(&blobs))?;
            // Also if it was not there: a deletion that failed may have left it so without flushing.
            let flushed = if has_others {
                self.files.disk.flush_folder(&self.files.at(&blobs))
            } else {
                self.files.settle_missing(&blobs)
            };
            flushed.map_err(at(&blobs))
        })
    }

    /// Takes something away, with the room that it needs.
    pub(crate) fn upkeep(
        &self,
        state: &mut State,
        delete: impl Fn() -> Result<(), Refused>,
    ) -> Result<(), StoreFailure> {
        let now = self.clock.now();
        let deleted = state.reserve.write(&self.files, &now, Need::Upkeep, delete);
        deleted.map_err(|refused| refused.told())
    }

    /// The mark is on disk before anything goes, also if a process that was killed left it without flushing, and goes only
    /// when no name of the rest is left there.
    fn delete_what_it_held(&self, stream: &StreamName) -> Result<(), Refused> {
        let [events, blobs] = [layout::stream(stream), layout::blobs(stream)];
        self.files.settle(&events).map_err(at(&events))?;
        let blobs_removed = self
            .remove(&blobs, |_| true)
            .and_then(|()| self.files.remove_folder(&blobs).map_err(at(&blobs)));
        let folder = self.files.at(&events);
        let events_removed = self
            .remove(&events, |name| name != GONE)
            .and_then(|()| self.files.disk.flush_folder(&folder).map_err(at(&events)));
        first_to_tell(blobs_removed.err(), events_removed.err())?;
        self.remove(&events, |_| true)?;
        self.files.remove_folder(&events).map_err(at(&events))
    }

    /// The same as the function, but it takes nothing more away once the storage is no longer in its place: what has these
    /// names then is of another one (STO-1.9).
    ///
    /// # Errors
    ///
    /// Those of the function.
    pub(crate) fn remove(
        &self,
        folder: &str,
        is_one: impl Fn(&str) -> bool,
    ) -> Result<(), Refused> {
        remove_each(&self.files, folder, is_one, |path| {
            if self.is_lost() {
                return Err(ErrorKind::NotFound.into());
            }
            self.files.remove(path)
        })
    }
}

/// Whether a stream has the mark of being deleted.
pub(crate) fn is_gone(files: &Files, stream: &StreamName) -> io::Result<bool> {
    let mark = files.at(&layout::stream(stream)).join(GONE);
    Ok(found(files.disk.look(&mark))?.is_some())
}

/// Takes away the files of a folder whose name is one of these: all that it can, before telling what it could not.
///
/// # Errors
///
/// The disk refuses one.
pub(crate) fn remove(
    files: &Files,
    folder: &str,
    is_one: impl Fn(&str) -> bool,
) -> Result<(), Refused> {
    remove_each(files, folder, is_one, |path| files.remove(path))
}

/// The same, as `take` takes each one away.
fn remove_each(
    files: &Files,
    folder: &str,
    is_one: impl Fn(&str) -> bool,
    take: impl Fn(&Path) -> io::Result<()>,
) -> Result<(), Refused> {
    let names = files.true_names(folder).map_err(at(folder))?;
    let mut kept = None;
    for name in names {
        let shown = shown_name(&name);
        if is_one(&shown) {
            let taken = take(&files.at(folder).join(name));
            let taken = taken.map_err(at(&layout::inside(folder, &shown)));
            kept = first_to_tell(kept, taken.err()).err();
        }
    }
    kept.map_or(Ok(()), Err)
}

/// Takes away a file, or a folder with all that it holds. What it leaves is not on disk until its folder is flushed.
///
/// # Errors
///
/// The disk refuses it. Part of it may have gone.
pub(crate) fn remove_whole(disk: &dyn Disk, path: &Path) -> io::Result<()> {
    remove_until(&|| false, disk, path)
}

/// The same, which may take long, unless whoever called is ending: then it is `Interrupted`.
///
/// # Errors
///
/// Those of `remove_whole`.
pub(crate) fn remove_until(
    is_ending: &dyn Fn() -> bool,
    disk: &dyn Disk,
    path: &Path,
) -> io::Result<()> {
    if is_ending() {
        return Err(ErrorKind::Interrupted.into());
    }
    match found(disk.look(path))? {
        None => Ok(()),
        Some(Thing::Folder) => {
            for name in disk.names(path)? {
                remove_until(is_ending, disk, &path.join(name))?;
            }
            disk.remove_folder(path)
        }
        Some(Thing::File { .. } | Thing::Strange) => disk.remove(path),
    }
}

/// Takes away what was never whole in the first level: all that it can, before telling what it could not.
///
/// # Errors
///
/// The disk refuses one.
pub(crate) fn remove_unfinished(files: &Files) -> Result<(), Refused> {
    let is_one = |name: &str| name.starts_with(UNFINISHED);
    remove_each(files, STORAGE, is_one, |path| {
        remove_whole(&*files.disk, path)
    })
}

/// Of two refusals, that there is no room goes first, because the reserve can give it, and then the first one.
fn first_to_tell(one: Option<Refused>, other: Option<Refused>) -> Result<(), Refused> {
    match (one, other) {
        (Some(one), Some(other)) if other.is_full() && !one.is_full() => Err(other),
        (Some(refused), _) | (None, Some(refused)) => Err(refused),
        (None, None) => Ok(()),
    }
}
