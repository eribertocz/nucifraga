//! Whether a restore was cut, and what its `complete` says (STO-4.11). It is looked at only here, before anything is moved or
//! deleted: what is decided serves for the start, for every order of `restore`, for the copies and for the changes of key.

use std::io::{self, ErrorKind};

use crate::OpenFailure;
use crate::complete::{Complete, Entry, Way, entries, in_both};
use crate::disk::Thing;
use crate::files::{Files, STORAGE, found};
use crate::layout::{COMPLETE, HASH_OF_INDEX, REPLACED, RESTORING, damaged, inside};
use crate::refusal::{Refused, at, is_strange};
use crate::shown_path::shown_name;
use crate::verify::BYTES_OF_HASH;

/// A restore that was cut once all that comes in was there.
#[derive(Debug)]
pub(crate) struct Cut {
    /// The folder that has its `complete`.
    pub(crate) folder: &'static str,
    pub(crate) complete: Complete,
}

/// Why it is not known whether one was cut, or how it goes on. Nothing was touched.
#[derive(Debug)]
pub(crate) enum Unclear {
    /// The disk refuses to say whether `complete` is in this folder.
    Unseen(&'static str, Refused),
    /// It is there, and the disk refuses what is needed to go on.
    Unread(Refused),
    /// The only one that there is cannot be read as such, or does not agree with what there is.
    Mark {
        damage: OpenFailure,
        /// Whether it says that it is of a restore apart, and is where one leaves it.
        is_apart: bool,
    },
    /// There is one in both folders, or something else is in the place of a folder.
    Damaged(OpenFailure),
}

impl From<Unclear> for OpenFailure {
    fn from(unclear: Unclear) -> Self {
        match unclear {
            Unclear::Unseen(folder, _) => Self::restoring(folder),
            Unclear::Unread(refused) => Self::RestoreCut(refused.path()),
            Unclear::Mark { damage, .. } | Unclear::Damaged(damage) => damage,
        }
    }
}

/// The restore that was cut, if there is one.
///
/// # Errors
///
/// Those of `Unclear`. While somebody else moves the names, what is there may look damaged: only whoever has a lock can tell it.
pub(crate) fn cut(files: &Files) -> Result<Option<Cut>, Unclear> {
    let is_coming = has_complete(files, RESTORING)?;
    let is_undoing = match has_complete(files, REPLACED) {
        // Without a restore that was cut nothing goes through it, and the storage can be used (STO-4.13).
        Err(Unclear::Damaged(_)) if !is_coming => false,
        // One was cut, whatever the disk does not say of the other folder.
        Err(Unclear::Unseen(_, refused)) if is_coming => return Err(Unclear::Unread(refused)),
        looked => looked?,
    };
    match (is_coming, is_undoing) {
        (false, false) => Ok(None),
        // No one knows which of the two is good.
        (true, true) => Err(Unclear::Damaged(left(&inside(REPLACED, COMPLETE)))),
        (true, false) => read(files, RESTORING),
        (false, true) => read(files, REPLACED),
    }
}

/// The damage of what has this path, which a restore left.
fn left(path: &str) -> OpenFailure {
    OpenFailure::left_by_restore(damaged(path))
}

/// Whether `complete` is in one of the two folders. What is in the place of the folder and is no folder is not opened: the only
/// copy of a part of what there was may be behind it.
fn has_complete(files: &Files, folder: &'static str) -> Result<bool, Unclear> {
    let unseen = |path: &str, failure| {
        let refused = at(path)(failure);
        match refused.damage() {
            Some(damage) => Unclear::Damaged(OpenFailure::left_by_restore(damage)),
            None => Unclear::Unseen(folder, refused),
        }
    };
    let there = found(files.disk.look(&files.at(folder)));
    match there.map_err(|failure| unseen(folder, failure))? {
        Some(Thing::Folder) => {
            let path = inside(folder, COMPLETE);
            has(files, &path).map_err(|failure| unseen(&path, failure))
        }
        Some(_) => Err(unseen(folder, ErrorKind::NotADirectory.into())),
        None => Ok(false),
    }
}

pub(crate) fn has(files: &Files, path: &str) -> io::Result<bool> {
    match found(files.disk.look(&files.at(path))) {
        // What leads to it is no folder.
        Err(failure) if failure.kind() == ErrorKind::NotADirectory => Ok(false),
        looked => Ok(looked?.is_some()),
    }
}

/// What the only `complete` that there is says. Nothing, if it was deleted meanwhile.
fn read(files: &Files, folder: &'static str) -> Result<Option<Cut>, Unclear> {
    let path = inside(folder, COMPLETE);
    let unreadable = || Unclear::Mark {
        damage: left(&path),
        is_apart: false,
    };
    // Only Nucifraga writes it, so it is read whatever its length (STO-4.11).
    let content = match files.read(folder, COMPLETE, usize::MAX) {
        Err(failure) if is_strange(&failure) => return Err(unreadable()),
        read => read.map_err(|failure| Unclear::Unread(at(&path)(failure)))?,
    };
    let Some(content) = content else {
        return Ok(None);
    };
    let complete = Complete::of(&content).ok_or_else(unreadable)?;
    // No other order begins there.
    if folder == REPLACED && complete.way != Way::Undo {
        return Err(unreadable());
    }
    if let Some(damage) = what_disagrees(files, folder, &complete)? {
        return Err(Unclear::Mark {
            damage,
            is_apart: complete.way == Way::Apart,
        });
    }
    Ok(Some(Cut { folder, complete }))
}

/// Whether what came in is of the backup that `complete` says. What is kept is of none.
fn is_of_its_backup(files: &Files, complete: &Complete) -> Result<bool, Unclear> {
    let Some(hash) = &complete.backup else {
        return Ok(true);
    };
    let expected = format!("{}\n", hash.as_str());
    match files.read(RESTORING, HASH_OF_INDEX, BYTES_OF_HASH) {
        Err(failure) if is_strange(&failure) => Ok(false),
        Err(failure) => {
            let path = inside(RESTORING, HASH_OF_INDEX);
            Err(Unclear::Unread(at(&path)(failure)))
        }
        Ok(content) => Ok(content.is_some_and(|content| content == expected.as_bytes())),
    }
}

/// The damage of the first thing that is not as a restore that was cut leaves it. To go on would delete what nobody named, or
/// write over it. What only has to be moved goes last, because then the restore can be ended.
fn what_disagrees(
    files: &Files,
    folder: &str,
    complete: &Complete,
) -> Result<Option<OpenFailure>, Unclear> {
    if !is_of_its_backup(files, complete)? {
        return Ok(Some(left(&inside(folder, COMPLETE))));
    }
    let of =
        |folder| entries(files, folder).map_err(|failure| Unclear::Unread(at(folder)(failure)));
    let [waiting, present] = [of(folder)?, of(STORAGE)?];
    let has_none_in_place = complete.are_all_in(&waiting);
    // What there was is still in its place. What was kept begins to come in only once it is in `restoring`.
    let is_of_before = folder == REPLACED || has_none_in_place && complete.way != Way::Apart;
    let in_place: &[Entry] = if is_of_before { &[] } else { &present };
    if let Some(name) = complete.not_in_one(&waiting, in_place) {
        return Ok(Some(left(&inside(folder, name))));
    }
    let stray = |folder, entry: &Entry| {
        OpenFailure::not_of_restore(&inside(folder, &shown_name(&entry.name)))
    };
    if let Some(entry) = complete.unnamed(&waiting) {
        return Ok(Some(stray(folder, entry)));
    }
    let unread = |failure| Unclear::Unread(at(REPLACED)(failure));
    // It is made only when the first thing goes there.
    if complete.way == Way::First && has_none_in_place && has(files, REPLACED).map_err(unread)? {
        let kept = of(REPLACED)?;
        // What is kept was moved there by the restore, so the other one came later.
        return Ok(in_both(&present, &kept).map(|entry| stray(STORAGE, entry)));
    }
    Ok(None)
}
