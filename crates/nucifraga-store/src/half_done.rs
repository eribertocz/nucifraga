//! The steps with which a restore changes what there is, by whole entries of the first level, and how one that was cut goes
//! on (STO-4.10, STO-4.11). `models/restore_cut.py` cuts them after each one.

use std::ffi::OsStr;
use std::io;

use nucifraga_ports::{StoreFailure, StoredPath};

use crate::OpenFailure;
use crate::complete::{Complete, Entry, Way, entries};
use crate::cut::{Cut, Unclear, has};
use crate::deletion::remove_whole;
use crate::disk::Thing;
use crate::files::{Files, STORAGE, found};
use crate::layout::{COMPLETE, COPYING, REPLACED, RESTORING, damaged, inside};
use crate::lock::{Lock, Unlocked};
use crate::orders::{Moment, RestoreFailure};
use crate::refusal::{Refused, at};
use crate::shown_path::shown_name;
use crate::stopped::Stopped;

/// Whether what there was before a restore is kept. An empty folder keeps nothing.
///
/// # Errors
///
/// The disk refuses to say it.
pub(crate) fn is_kept(files: &Files) -> Result<bool, Refused> {
    let is_there = has(files, REPLACED).map_err(at(REPLACED))?;
    if !is_there {
        return Ok(false);
    }
    let entries = entries(files, REPLACED).map_err(at(REPLACED))?;
    Ok(!entries.is_empty())
}

/// Whether what there was before is kept, once no restore is half done: then what is there and is no folder is only in the way.
///
/// # Errors
///
/// The disk refuses to say it, or what is there is no folder.
pub(crate) fn keeps(files: &Files) -> Result<bool, Stopped> {
    is_kept(files).map_err(|refused| match refused.damage() {
        Some(StoreFailure::Damaged(path)) => OpenFailure::InTheWay(path).into(),
        _ => refused.into(),
    })
}

/// A restore that ended.
pub(crate) struct Ended {
    pub(crate) complete: Complete,
    /// What is left of what it brought, if the disk does not let it be deleted. Nobody can take it for good.
    pub(crate) left: Option<StoredPath>,
}

/// Why a restore was not ended, by the moment that it had reached.
#[derive(Debug)]
pub(crate) enum Unended {
    /// The disk refuses this, and nothing of the storage was moved nor deleted. Of one that was cut, it is only looked for.
    Unbegun(Refused),
    /// The disk refuses this while `complete` is there, and the next one goes on.
    Cut(Refused),
    /// All is in its place, and it is not certain on the disk that `complete` is gone.
    NotCertain(Complete, Refused),
    /// This is damaged, and nothing was touched.
    Damaged(OpenFailure),
}

impl From<Refused> for Unended {
    fn from(refused: Refused) -> Self {
        match refused.damage() {
            Some(damage) => Self::Damaged(OpenFailure::left_by_restore(damage)),
            None => Self::Unbegun(refused),
        }
    }
}

impl From<Unclear> for Unended {
    fn from(unclear: Unclear) -> Self {
        match unclear {
            Unclear::Unseen(_, refused) => Self::Unbegun(refused),
            // It had begun before this one found it.
            Unclear::Unread(refused) => Self::Cut(refused),
            Unclear::Mark { damage, .. } | Unclear::Damaged(damage) => Self::Damaged(damage),
        }
    }
}

impl From<Unended> for OpenFailure {
    fn from(unended: Unended) -> Self {
        match unended {
            Unended::Unbegun(refused) => refused.told().into(),
            Unended::Cut(refused) => Self::RestoreCut(refused.path()),
            Unended::NotCertain(_, refused) => Self::RestoreNotCertain(refused.path()),
            Unended::Damaged(damage) => damage,
        }
    }
}

/// Ends a restore that was found cut, and says what is left of it. Whoever calls has both locks.
///
/// # Errors
///
/// Those of `Unended`.
pub(crate) fn end(files: &Files, cut: Cut) -> Result<Ended, Unended> {
    carry_on(files, cut).map_err(|unended| match unended {
        // It had begun before this one found it.
        Unended::Unbegun(refused) => Unended::Cut(refused),
        unended => unended,
    })
}

/// Ends a restore that was cut (STO-4.11). What is left of what it brought is for the rest of the start.
///
/// # Errors
///
/// Somebody copies the storage, or those of `end`.
pub(crate) fn end_at_the_start(files: &Files, cut: Cut) -> Result<(), OpenFailure> {
    let _alone = Lock::take(files, COPYING).map_err(|unlocked| match unlocked {
        Unlocked::Refused(refused) if refused.damage().is_none() => {
            OpenFailure::RestoreCut(refused.path())
        }
        unlocked => unlocked.into(),
    })?;
    end(files, cut)?;
    Ok(())
}

/// Does all that follows once `complete` is written.
///
/// # Errors
///
/// Those of `Unended`.
pub(crate) fn carry_on(files: &Files, cut: Cut) -> Result<Ended, Unended> {
    let Cut { folder, complete } = cut;
    if folder == REPLACED {
        settle(files)?;
        // One that was never complete.
        discard_unfinished(files)?;
        carry(
            files,
            (STORAGE, REPLACED.as_ref()),
            (STORAGE, RESTORING.as_ref()),
        )?;
    }
    settle(files)?;
    let path = inside(RESTORING, COMPLETE);
    let waiting = entries(files, RESTORING).map_err(at(RESTORING))?;
    let present = entries(files, STORAGE).map_err(at(STORAGE))?;
    // One that is missing has already come in, and then nothing of before is left.
    if complete.are_all_in(&waiting) && !present.is_empty() {
        if complete.way == Way::First {
            make_replaced(files)?;
        }
        take_away(files, complete.way, &present).map_err(Unended::Cut)?;
        settle(files).map_err(Unended::Cut)?;
    }
    bring_in(files, &complete, &waiting)?;
    let removed = files.disk.remove(&files.at(&path));
    removed.map_err(at(&path)).map_err(Unended::Cut)?;
    if let Err(failure) = files.disk.flush_folder(&files.at(RESTORING)) {
        return Err(Unended::NotCertain(complete, at(RESTORING)(failure)));
    }
    let left = discard_unfinished(files).err();
    Ok(Ended {
        complete,
        left: left.and_then(|refused| refused.path()),
    })
}

/// Leaves on disk what a step did. It goes also before the first one: a process that was killed may have left names that
/// everybody sees, and that a cut of the power would take once the next step had begun.
fn settle(files: &Files) -> Result<(), Refused> {
    for folder in [RESTORING, REPLACED] {
        settle_there(files, folder).map_err(at(folder))?;
    }
    files.flush_storage()
}

fn make_replaced(files: &Files) -> Result<(), Refused> {
    if files.has_folder(REPLACED).map_err(at(REPLACED))? {
        return Ok(());
    }
    let made = files.disk.make_folder(&files.at(REPLACED));
    made.map_err(at(REPLACED))?;
    files.flush_storage()
}

/// Takes away what there was before.
fn take_away(files: &Files, way: Way, present: &[Entry]) -> Result<(), Refused> {
    for Entry { name, .. } in present {
        match way {
            Way::First => carry(files, (STORAGE, name), (REPLACED, name))?,
            Way::Again | Way::Undo => {
                let removed = remove_whole(&*files.disk, &files.storage.join(name));
                removed.map_err(at(&shown_name(name)))?;
            }
            // There was nothing, and what somebody has put there since is not ours to delete.
            Way::Apart => {}
        }
    }
    Ok(())
}

/// Puts in its place what is still waiting. Whatever somebody took away or put there meanwhile, two states are never mixed.
fn bring_in(files: &Files, complete: &Complete, waiting: &[Entry]) -> Result<(), Unended> {
    let present = entries(files, STORAGE).map_err(at(STORAGE));
    let present = present.map_err(Unended::Cut)?;
    if let Some(name) = complete.not_in_one(waiting, &present) {
        let damage = damaged(&inside(RESTORING, name));
        return Err(Unended::Damaged(OpenFailure::left_by_restore(damage)));
    }
    for Entry { name, .. } in complete.of_these(waiting) {
        carry(files, (RESTORING, name), (STORAGE, name)).map_err(Unended::Cut)?;
    }
    settle(files).map_err(Unended::Cut)
}

/// Takes something from one folder to another. What is refused is told by the path that it had.
fn carry(files: &Files, from: (&str, &OsStr), to: (&str, &OsStr)) -> Result<(), Refused> {
    let path = inside(from.0, &shown_name(from.1));
    let [from, to] = [from, to].map(|(folder, name)| files.at(folder).join(name));
    files.disk.move_to(&from, &to).map_err(at(&path))
}

/// Deletes what a restore was bringing, if it never was complete or has already ended.
///
/// # Errors
///
/// The disk refuses it: then `restoring` is told, whatever it refused of it.
pub(crate) fn discard_unfinished(files: &Files) -> Result<(), Refused> {
    let discarded = settle_there(files, RESTORING).and_then(|is_there| {
        if is_there {
            remove_whole(&*files.disk, &files.at(RESTORING))?;
            // Each folder is flushed after each step (STO-4.10).
            files.disk.flush_folder(&files.storage)?;
        }
        Ok(())
    });
    discarded.map_err(at(RESTORING))
}

/// Whether there is something in the place of a folder of the first level. If there is, its names are on disk: that `complete` is
/// gone, before anything else goes, or what is left would be taken for the whole. What is no folder is not opened, because it
/// may never answer.
///
/// # Errors
///
/// The disk refuses it, and a cut of the power may bring back a name.
pub(crate) fn settle_there(files: &Files, folder: &str) -> io::Result<bool> {
    let there = found(files.disk.look(&files.at(folder)))?;
    if there == Some(Thing::Folder) {
        files.disk.flush_folder(&files.at(folder))?;
    }
    Ok(there.is_some())
}

/// Deletes what there was before a restore, so that there is never half of it with its name. It gives what is left of it, if the
/// disk does not let it be deleted: it has a name that nobody reads, and the next start deletes it.
///
/// # Errors
///
/// It has its name; or it has another one, and only that is not certain on the disk.
pub(crate) fn discard_replaced(files: &Files) -> Result<Option<StoredPath>, Stopped> {
    let unfinished = files.unfinished_name().map_err(at(REPLACED))?;
    rename(files, REPLACED, &unfinished)?;
    files.flush_storage().map_err(|refused| {
        Stopped::Told(RestoreFailure::Refused(Moment::NotAccepted, refused.path()))
    })?;
    let removed = remove_whole(&*files.disk, &files.at(&unfinished));
    let removed = removed.and_then(|()| files.disk.flush_folder(&files.storage));
    let left = removed.map_err(at(&unfinished)).err();
    Ok(left.and_then(|refused| refused.path()))
}

/// Gives a folder of the first level a name that nobody reads.
///
/// # Errors
///
/// The disk refuses it, and it has one of the two names.
pub(crate) fn set_aside(files: &Files, name: &str, unfinished: &str) -> Result<(), Refused> {
    rename(files, name, unfinished)?;
    files.flush_storage()
}

fn rename(files: &Files, name: &str, unfinished: &str) -> Result<(), Refused> {
    let [from, to] = [name, unfinished].map(|name| (STORAGE, name.as_ref()));
    carry(files, from, to)
}
