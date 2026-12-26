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
use crate::half_done::{self, Unended, discard, discard_unfinished, has, is_kept};
use crate::kept_room::kept_room;
use crate::layout::{
    COMPLETE, COPYING, FORMAT, HASH_OF_INDEX, INDEX, LOCK, OF_THE_SYSTEM, REPLACED, RESTORING,
};
use crate::lock::Lock;
use crate::orders::{
    Before, Kept, Place, RestoreFailure, RestoreOrder, Restored, Resumed, Undone, VerifyFailure,
};
use crate::refusal::at;
use crate::verify::{self, Checked};
use crate::{OpenFailure, Outside, begin, keys};

/// Puts a backup in its place. If it was cut, the same order ends it, and so does the next start.
///
/// # Errors
///
/// Those of `RestoreFailure`. Nothing was changed, or it was cut and goes on.
pub fn restore(order: &RestoreOrder<'_>, outside: Outside) -> Result<Restored, RestoreFailure> {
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
    begin::make(&files)?;
    let _locks = locks(&files)?;
    if is_apart {
        admits_apart(&files)?;
    }
    let ended = end(&files)?;
    let hash = Hash::of_bytes(&checked.bytes[0]);
    let is_done = |ended: &Complete| ended.backup.as_ref() == Some(&hash);
    if !ended.as_ref().is_some_and(is_done) {
        let way = way(&files, &order.place)?;
        bring(&files, &source, &checked, way)?;
        end(&files)?;
    }
    Ok(Restored {
        at: checked.index.at,
        damaged,
        is_resumed: resumed(ended.as_ref()),
        before: match kept_room(&files) {
            Ok(None) => Before::Nothing,
            Ok(Some(bytes)) => Before::Bytes(bytes),
            // The restore has ended: whoever was told that it failed would believe that there is what there was.
            Err(_) => Before::Unknown,
        },
    })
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
) -> Result<Undone, RestoreFailure> {
    let files = files(storage, outside);
    let _locks = locks_of_storage(&files)?;
    let ended = end(&files)?;
    let is_resumed = resumed(ended.as_ref());
    if !is_kept(&files)? {
        return match ended {
            // The one that was cut was this one.
            Some(ended) if ended.way == Way::Undo => Ok(Undone {
                // It has ended. If the disk refuses the keys now, the next start says so.
                closed: paths(keys::closed(&files, key).unwrap_or_default()),
                is_resumed,
            }),
            _ => Err(RestoreFailure::NothingKept),
        };
    }
    let replaced = files.elsewhere(files.at(REPLACED), FORMAT);
    let closed = serves(&replaced, key).or_else(|failure| Err(in_replaced(failure)?))?;
    discard_unfinished(&files)?;
    half_done::say_that_it_comes_back(&files).map_err(|failure| {
        // If it says so already, what is left is to confirm it.
        or_cut(&files, failure.into(), StoredPath::ours(REPLACED).ok())
    })?;
    end(&files)?;
    Ok(Undone { closed, is_resumed })
}

/// Deletes what there was before the last restore: what there is now is right.
///
/// # Errors
///
/// Those of `RestoreFailure`. Nothing was deleted, or it is no longer kept and the next start deletes what is left.
pub fn keep(storage: PathBuf, outside: Outside) -> Result<Resumed, RestoreFailure> {
    let files = files(storage, outside);
    let _locks = locks_of_storage(&files)?;
    let ended = end(&files)?;
    if !is_kept(&files)? {
        return Err(RestoreFailure::NothingKept);
    }
    discard(&files, REPLACED)?;
    Ok(resumed(ended.as_ref()))
}

/// Ends a restore that was cut, if there is one, and says which one it was.
fn end(files: &Files) -> Result<Option<Complete>, RestoreFailure> {
    half_done::end(files).map_err(|unended| match unended {
        Unended::Refused(refused) => {
            let inside = refused.path();
            or_cut(files, OpenFailure::Unavailable.into(), inside)
        }
        damaged => OpenFailure::from(damaged).into(),
    })
}

/// What is told when the disk refuses `inside` in a step of a restore. If `complete` is there, the next start ends what the step
/// was doing, and that is what is told: whoever was told only that it failed would believe that there is what there was.
fn or_cut(files: &Files, failure: RestoreFailure, inside: Option<StoredPath>) -> RestoreFailure {
    // If not even that can be looked at, nobody knows it.
    if half_done::is_cut(files).unwrap_or(true) {
        RestoreFailure::Cut(inside)
    } else {
        failure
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
fn locks(files: &Files) -> Result<[Lock; 2], OpenFailure> {
    Ok([Lock::take(files, LOCK)?, Lock::take(files, COPYING)?])
}

/// The same, of a storage that is there. In a folder that never was one not even the files of the locks are made.
fn locks_of_storage(files: &Files) -> Result<[Lock; 2], RestoreFailure> {
    let names = files.disk.names(&files.storage)?;
    let ours = [LOCK, REPLACED, RESTORING];
    if !names.iter().any(|name| ours.iter().any(|one| name == one)) {
        return Err(RestoreFailure::NothingKept);
    }
    Ok(locks(files)?)
}

fn resumed(ended: Option<&Complete>) -> Resumed {
    match ended {
        Some(_) => Resumed::Restore,
        None => Resumed::Nothing,
    }
}

/// Whether a directory has nothing, or only a restore of this kind that was cut (STO-4.11). It may be there or not.
fn admits_apart(files: &Files) -> Result<(), RestoreFailure> {
    let files = files.elsewhere(files.storage.clone(), STORAGE);
    let Some(names) = found(files.disk.names(&files.storage))? else {
        return Ok(());
    };
    let admits = if has(&files, &format!("{RESTORING}/{COMPLETE}"))? {
        complete::read(&files)?.is_some_and(|complete| complete.way == Way::Apart)
    } else {
        let known = [LOCK, COPYING, RESTORING, OF_THE_SYSTEM];
        names.iter().all(|name| known.iter().any(|one| name == one))
    };
    admits.then_some(()).ok_or(RestoreFailure::NotEmpty)
}

/// Which restore it is, once none is half done.
fn way(files: &Files, place: &Place) -> Result<Way, RestoreFailure> {
    match place {
        Place::Apart(_) if complete::entries(files, STORAGE)?.is_empty() => Ok(Way::Apart),
        Place::Apart(_) => Err(RestoreFailure::NotEmpty),
        Place::Storage { kept, .. } => match (is_kept(files)?, kept) {
            (false, _) => Ok(Way::First),
            (true, Kept::Stays) => Ok(Way::Again),
            (true, Kept::Prevents) => Err(RestoreFailure::RestoredBefore),
        },
    }
}

/// Copies a backup beside what there is, and says that it is complete. After a failure nothing of it is left, if the disk
/// lets it be deleted.
fn bring(files: &Files, source: &Files, checked: &Checked, way: Way) -> Result<(), RestoreFailure> {
    remove_unfinished(files).map_err(|refused| refused.told())?;
    discard_unfinished(files)?;
    files.disk.make_folder(&files.at(RESTORING))?;
    let brought = copy(files, source, checked).and_then(|()| {
        // Every folder is on disk before `complete` says so (STO-4.10).
        files.disk.flush_folder(&files.storage)?;
        let paths = checked.index.files.items().iter();
        let firsts = paths.map(|file| file.path.as_str().split('/').next().unwrap_or_default());
        let mut entries: Vec<String> = firsts.map(str::to_owned).collect();
        entries.dedup();
        let complete = Complete {
            way,
            backup: Some(Hash::of_bytes(&checked.bytes[0])),
            entries,
        };
        Ok(files.replace(RESTORING, COMPLETE, complete.written().as_bytes())?)
    });
    brought.map_err(|failure| abandoned(files, failure))
}

/// Deletes what was being brought, and gives what is told. The reason goes first. If what is left does not say that it is
/// complete, nobody reads it, and the next order or the next start deletes it. If it said so, they may end the restore, and this
/// is what is told.
fn abandoned(files: &Files, reason: RestoreFailure) -> RestoreFailure {
    let complete = files.at(RESTORING).join(COMPLETE);
    // Also if it seems to have gone: until that is on disk, a cut of the power may bring it back.
    let was_complete = half_done::is_cut(files).is_ok_and(|is_cut| is_cut);
    let path = format!("{RESTORING}/{COMPLETE}");
    let discarded = found(files.disk.remove(&complete)).map_err(at(&path));
    match discarded.and_then(|_| discard_unfinished(files)) {
        Err(refused) if was_complete => RestoreFailure::Cut(refused.path()),
        _ => reason,
    }
}

/// Each file is compared again with the index, because it is another reading.
fn copy(files: &Files, source: &Files, checked: &Checked) -> Result<(), RestoreFailure> {
    let mut copy = Copy::new(files.elsewhere(files.at(RESTORING), STORAGE));
    for file in checked.index.files.items() {
        let path = file.path.as_str();
        let (folder, name) = path.rsplit_once('/').unwrap_or((STORAGE, path));
        let content = verify::read(source, folder, name, verify::length(file))?;
        if Hash::of_bytes(&content) != file.sha256 {
            return Err(verify::damaged([path.to_owned()]).into());
        }
        copy.put(path.to_owned(), &content)?;
    }
    for (name, content) in [INDEX, HASH_OF_INDEX].into_iter().zip(&checked.bytes) {
        copy.put(name.to_owned(), content)?;
    }
    Ok(copy.flush()?)
}

/// Whether the installation key opens those of a backup, but the ones that were damaged.
fn opens(
    source: &Files,
    key: &InstallationKey,
    damaged: &[StoredPath],
) -> Result<(), RestoreFailure> {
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
        Err(OpenFailure::Unavailable) => Err(VerifyFailure::Unavailable.into()),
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
        failure => failure,
    })
}

/// It never gives the path of the storage in use instead: if this one cannot be told, the order is refused.
fn path_in_replaced(path: &StoredPath) -> Result<StoredPath, OpenFailure> {
    let path = StoredPath::as_it_came(format!("{REPLACED}/{}", path.as_str()));
    path.map_err(|_| OpenFailure::Unavailable)
}
