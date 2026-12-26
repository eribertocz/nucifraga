//! The orders of `restore` (STO-4.10, STO-4.11): a backup takes the place of what there is, what there was comes back, or it
//! is no longer kept. At any moment there is the whole state of before or the whole one that comes in.

use std::path::PathBuf;

use nucifraga_contracts::Hash;
use nucifraga_ports::{StoreFailure, StoredPath};

use crate::change::is_ours;
use crate::cipher::InstallationKey;
use crate::complete::{self, Complete, Way};
use crate::copy::Copy;
use crate::deletion::remove_unfinished;
use crate::files::{Files, STORAGE, found};
use crate::half_done::{self, Ended, Unended, discard_unfinished, has_complete, is_kept};
use crate::kept_room::kept_room;
use crate::layout::{
    COMPLETE, COPYING, FORMAT, HASH_OF_INDEX, INDEX, LOCK, OF_THE_SYSTEM, REPLACED, RESTORING,
    inside,
};
use crate::lock::{Lock, Unlocked};
use crate::orders::{
    Accepted, Before, Kept, Moment, Place, RestoreFailure, RestoreOrder, Restored, Resumed, Undone,
    Unrestored, VerifyFailure,
};
use crate::refusal::{Refused, at};
use crate::stopped::Stopped;
use crate::verify::{self, Checked};
use crate::{OpenFailure, Outside, begin, keys};

/// Puts a backup in its place. If it was cut, the same order ends it, and so does the next start.
///
/// # Errors
///
/// Those of `RestoreFailure`. Nothing was changed, or it was cut and goes on.
pub fn restore(order: &RestoreOrder<'_>, outside: Outside) -> Result<Restored, Unrestored> {
    let mut is_resumed = Resumed::Nothing;
    let restored = put_in_place(order, outside, &mut is_resumed);
    restored.map_err(|stopped| stopped.told(Moment::NotRestored, is_resumed))
}

/// Puts back what there was before the last restore, and deletes what there is.
///
/// # Errors
///
/// Those of `RestoreFailure`. Nothing was changed, or it was cut and goes on.
pub fn undo(
    storage: PathBuf,
    key: &InstallationKey,
    outside: Outside,
) -> Result<Undone, Unrestored> {
    let mut is_resumed = Resumed::Nothing;
    let undone = put_back(&files(storage, outside), key, &mut is_resumed);
    undone.map_err(|stopped| stopped.told(Moment::NotRestored, is_resumed))
}

/// Deletes what there was before the last restore: what there is now is right.
///
/// # Errors
///
/// Those of `RestoreFailure`. What there is now was not touched.
pub fn keep(storage: PathBuf, outside: Outside) -> Result<Accepted, Unrestored> {
    let mut is_resumed = Resumed::Nothing;
    let accepted = accept(&files(storage, outside), &mut is_resumed);
    accepted.map_err(|stopped| stopped.told(Moment::NotAccepted, is_resumed))
}

fn put_in_place(
    order: &RestoreOrder<'_>,
    outside: Outside,
    is_resumed: &mut Resumed,
) -> Result<Restored, Stopped> {
    let (path, is_apart) = match &order.place {
        Place::Storage { path, .. } => (path, false),
        Place::Apart(path) => (path, true),
    };
    let files = files(path.clone(), outside);
    let source = verify::of_backup(&order.source, files.disk.clone());
    let checked = verify::check(&source)?;
    let damaged = checked.damaged();
    opens(&source, order.key, &damaged)?;
    if is_apart {
        admits_apart(&files)?;
    }
    begin::make(&files).map_err(at(STORAGE))?;
    let _locks = locks(&files)?;
    if is_apart {
        admits_apart(&files)?;
    }
    let hash = Hash::of_bytes(&checked.bytes[0]);
    let is_this_one = |complete: &Complete| complete.backup.as_ref() == Some(&hash);
    // Apart, whatever ended is all that there is.
    let is_own = |complete: &Complete| is_apart || is_this_one(complete);
    let ended = match end(&files, is_own, is_resumed)? {
        Some(ended) if is_this_one(&ended.complete) => ended,
        Some(_) if is_apart => return Err(RestoreFailure::NotEmpty.into()),
        _ => {
            let way = way(&files, &order.place)?;
            bring(&files, &source, &checked, way)?;
            half_done::carry_on(&files)?
        }
    };
    Ok(Restored {
        at: checked.index.at,
        damaged,
        is_resumed: *is_resumed,
        before: match kept_room(&files) {
            Ok(None) => Before::Nothing,
            Ok(Some(bytes)) => Before::Bytes(bytes),
            // The restore has ended: whoever was told that it failed would believe that there is what there was.
            Err(_) => Before::Unknown,
        },
        left: ended.left.into_iter().collect(),
    })
}

fn put_back(
    files: &Files,
    key: &InstallationKey,
    is_resumed: &mut Resumed,
) -> Result<Undone, Stopped> {
    let _locks = locks_of_storage(files)?;
    let is_undo = |complete: &Complete| complete.way == Way::Undo;
    let ended = end(files, is_undo, is_resumed)?;
    if let Some(ended) = ended.filter(|ended| is_undo(&ended.complete)) {
        // The one that was cut was this one.
        return Ok(Undone {
            // It has ended. If the disk refuses the keys now, the next start says so.
            closed: paths(keys::closed(files, key).unwrap_or_default()),
            is_resumed: *is_resumed,
            left: ended.left.into_iter().collect(),
        });
    }
    if !is_kept(files)? {
        return Err(nothing_kept(files));
    }
    let replaced = files.elsewhere(files.at(REPLACED), FORMAT);
    let closed = serves(&replaced, key).or_else(|failure| Err(in_replaced(failure)?))?;
    discard_unfinished(files)?;
    let entries = complete::entries(files, REPLACED).map_err(at(REPLACED))?;
    let complete = Complete {
        way: Way::Undo,
        backup: None,
        entries: entries.into_iter().map(|entry| entry.written).collect(),
    };
    complete.put(files, REPLACED)?;
    let ended = half_done::carry_on(files)?;
    Ok(Undone {
        closed,
        is_resumed: *is_resumed,
        left: ended.left.into_iter().collect(),
    })
}

fn accept(files: &Files, is_resumed: &mut Resumed) -> Result<Accepted, Stopped> {
    let _locks = locks_of_storage(files)?;
    let ended = end(files, |_| false, is_resumed)?;
    if !is_kept(files)? {
        return Err(nothing_kept(files));
    }
    let left = [
        ended.and_then(|ended| ended.left),
        half_done::discard_replaced(files)?,
    ];
    Ok(Accepted {
        is_resumed: *is_resumed,
        left: left.into_iter().flatten().collect(),
    })
}

/// Ends a restore that was cut, if there is one, and notes that it did. `is_own` says whether it is the one that was asked for: of
/// any other one, once all of it is in its place, what is told is that the one that was asked for did not begin.
fn end(
    files: &Files,
    is_own: impl Fn(&Complete) -> bool,
    is_resumed: &mut Resumed,
) -> Result<Option<Ended>, Stopped> {
    match half_done::end(files) {
        Ok(None) => Ok(None),
        Ok(ended) => {
            *is_resumed = Resumed::Restore;
            Ok(ended)
        }
        Err(Unended::NotCertain(complete, refused)) if !is_own(&complete) => {
            *is_resumed = Resumed::Restore;
            Err(Stopped::Unbegun(refused.path()))
        }
        Err(unended) => Err(unended.into()),
    }
}

/// That nothing is kept is told only once it is on disk: another order may have just given it another name.
fn nothing_kept(files: &Files) -> Stopped {
    match files.flush_storage() {
        Ok(()) => RestoreFailure::NothingKept.into(),
        Err(refused) => Stopped::Unbegun(refused.path()),
    }
}

fn files(storage: PathBuf, outside: Outside) -> Files {
    Files {
        storage,
        sign: LOCK,
        disk: outside.disk.into(),
        randomness: outside.randomness.into(),
    }
}

/// Nobody else uses the storage nor copies it.
fn locks(files: &Files) -> Result<[Lock; 2], Unlocked> {
    Ok([Lock::take(files, LOCK)?, Lock::take(files, COPYING)?])
}

/// The same, of a storage that is there. In a folder that never was one not even the files of the locks are made.
fn locks_of_storage(files: &Files) -> Result<[Lock; 2], Stopped> {
    let names = files.disk.names(&files.storage).map_err(at(STORAGE))?;
    let ours = [LOCK, REPLACED, RESTORING];
    if !names.iter().any(|name| ours.iter().any(|one| name == one)) {
        return Err(nothing_kept(files));
    }
    Ok(locks(files)?)
}

/// Whether a directory has nothing, or only a restore of this kind that was cut (STO-4.11). It may be there or not.
fn admits_apart(files: &Files) -> Result<(), Stopped> {
    let files = files.elsewhere(files.storage.clone(), STORAGE);
    let Some(names) = found(files.disk.names(&files.storage)).map_err(at(STORAGE))? else {
        return Ok(());
    };
    let path = inside(RESTORING, COMPLETE);
    let admits = if has_complete(&files, RESTORING).map_err(at(&path))? {
        let complete = complete::read(&files).map_err(at(&path))?;
        complete.is_some_and(|complete| complete.way == Way::Apart)
    } else {
        let known = [LOCK, COPYING, RESTORING, OF_THE_SYSTEM];
        names.iter().all(|name| known.iter().any(|one| name == one))
    };
    admits.then_some(()).ok_or(RestoreFailure::NotEmpty.into())
}

/// Which restore it is, once none is half done.
fn way(files: &Files, place: &Place) -> Result<Way, Stopped> {
    match place {
        Place::Apart(_) => {
            let entries = complete::entries(files, STORAGE).map_err(at(STORAGE))?;
            let is_empty = entries.is_empty();
            let way = is_empty.then_some(Way::Apart);
            way.ok_or(RestoreFailure::NotEmpty.into())
        }
        Place::Storage { kept, .. } => match (is_kept(files)?, kept) {
            (false, _) => Ok(Way::First),
            (true, Kept::Stays) => Ok(Way::Again),
            (true, Kept::Prevents) => Err(RestoreFailure::RestoredBefore.into()),
        },
    }
}

/// Copies a backup beside what there is, and says that it is complete. After a failure nothing of it is left, if the disk
/// lets it be deleted.
fn bring(files: &Files, source: &Files, checked: &Checked, way: Way) -> Result<(), Stopped> {
    remove_unfinished(files)?;
    discard_unfinished(files)?;
    let made = files.disk.make_folder(&files.at(RESTORING));
    made.map_err(at(RESTORING))?;
    let brought = copy(files, source, checked).and_then(|()| {
        // Every folder is on disk before `complete` says so (STO-4.10).
        files.flush_storage()?;
        let paths = checked.index.files.items().iter();
        let firsts = paths.map(|file| file.path.as_str().split('/').next().unwrap_or_default());
        let mut entries: Vec<String> = firsts.map(str::to_owned).collect();
        entries.dedup();
        let complete = Complete {
            way,
            backup: Some(Hash::of_bytes(&checked.bytes[0])),
            entries,
        };
        complete.put(files, RESTORING)
    });
    brought.inspect_err(|_| abandon(files))
}

/// Deletes what was being brought. The reason goes first: what is left without `complete` nobody reads, and if `complete` cannot
/// be deleted, all is there, and the same order or the next start ends it.
fn abandon(files: &Files) {
    let path = inside(RESTORING, COMPLETE);
    let removed = found(files.disk.remove(&files.at(&path))).map_err(at(&path));
    let discarded = removed.and_then(|_| discard_unfinished(files));
    discarded.unwrap_or_default();
}

/// Each file is compared again with the index, because it is another reading.
fn copy(files: &Files, source: &Files, checked: &Checked) -> Result<(), Stopped> {
    let mut copy = Copy::new(files.elsewhere(files.at(RESTORING), STORAGE));
    let of_copy = |refused: Refused| refused.inside(RESTORING);
    for file in checked.index.files.items() {
        let path = file.path.as_str();
        let (folder, name) = path.rsplit_once('/').unwrap_or((STORAGE, path));
        let content = verify::read(source, folder, name, verify::length(file))?;
        if Hash::of_bytes(&content) != file.sha256 {
            return Err(verify::damaged([path.to_owned()]).into());
        }
        copy.put(path.to_owned(), &content).map_err(of_copy)?;
    }
    for (name, content) in [INDEX, HASH_OF_INDEX].into_iter().zip(&checked.bytes) {
        copy.put(name.to_owned(), content).map_err(of_copy)?;
    }
    Ok(copy.flush().map_err(of_copy)?)
}

/// Whether the installation key opens those of a backup, but the ones that were damaged.
fn opens(source: &Files, key: &InstallationKey, damaged: &[StoredPath]) -> Result<(), Stopped> {
    let checked = begin::check_essential_keys(source, key);
    let closed = checked.and_then(|()| Ok(keys::closed(source, key)?));
    // What is not one that it names. That the disk refuses one says nothing of the installation key.
    let first = |closed: Vec<StoreFailure>| {
        let is_named = |failure: &StoreFailure| matches!(failure, StoreFailure::Damaged(path) if damaged.contains(path));
        closed.into_iter().find(|failure| !is_named(failure))
    };
    match closed.map(first) {
        Ok(None) => Ok(()),
        // It is not solved as in a storage: another installation key is needed.
        Ok(Some(StoreFailure::Damaged(_))) | Err(OpenFailure::OneKey(_)) => {
            Err(OpenFailure::Key.into())
        }
        Ok(Some(_)) => Err(VerifyFailure::Unavailable.into()),
        // Nobody may take it for something of the storage in use.
        Err(OpenFailure::Damaged(path)) => Err(VerifyFailure::Damaged(vec![path]).into()),
        Err(OpenFailure::Refused(_) | OpenFailure::Unavailable) => {
            Err(VerifyFailure::Unavailable.into())
        }
        Err(failure) => Err(failure.into()),
    }
}

/// Whether what was kept has what nothing works without. It gives the other keys that are of no use.
fn serves(kept: &Files, key: &InstallationKey) -> Result<Vec<StoredPath>, OpenFailure> {
    is_ours(kept)?;
    begin::check_installation(kept)?;
    begin::check_essential_keys(kept, key)?;
    Ok(paths(keys::closed(kept, key)?))
}

/// Of what there was, that the disk refuses a key is only told, as if it did not open.
fn paths(closed: Vec<StoreFailure>) -> Vec<StoredPath> {
    let paths = closed.into_iter().filter_map(|failure| match failure {
        StoreFailure::Damaged(path) | StoreFailure::Refused(path) => Some(path),
        StoreFailure::TooLarge | StoreFailure::Unavailable => None,
    });
    paths.collect()
}

/// So nobody takes it for the path of the storage in use.
fn in_replaced(failure: OpenFailure) -> Result<OpenFailure, OpenFailure> {
    Ok(match failure {
        OpenFailure::Damaged(path) => OpenFailure::Damaged(path_in_replaced(&path)?),
        OpenFailure::OneKey(path) => OpenFailure::OneKey(path_in_replaced(&path)?),
        OpenFailure::Refused(path) => OpenFailure::Refused(path_in_replaced(&path)?),
        failure => failure,
    })
}

/// It never gives the path of the storage in use instead: if this one cannot be told, the order is refused.
fn path_in_replaced(path: &StoredPath) -> Result<StoredPath, OpenFailure> {
    let path = StoredPath::as_it_came(format!("{REPLACED}/{}", path.as_str()));
    path.map_err(|_| OpenFailure::Unavailable)
}
