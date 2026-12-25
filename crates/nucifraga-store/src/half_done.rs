//! The steps with which a restore changes what there is, by whole entries of the first level, and how one that was cut goes
//! on (STO-4.10, STO-4.11). `models/restore_cut.py` cuts them after each one.

use std::io::{self, ErrorKind};

use nucifraga_contracts::{Hash, Word};
use nucifraga_ports::StoreFailure;

use crate::OpenFailure;
use crate::deletion::remove_whole;
use crate::files::{Files, STORAGE, UNFINISHED, found};
use crate::layout::{
    COMPLETE, COPYING, LOCK, OF_THE_SYSTEM, REPLACED, RESERVE, RESTORING, SOCKET, damaged,
};
use crate::refusal::is_strange;
use crate::shown_path::NOT_TEXT;

/// What a restore leaves in its place.
const NEVER_MOVED: [&str; 7] = [
    LOCK,
    COPYING,
    RESERVE,
    SOCKET,
    OF_THE_SYSTEM,
    RESTORING,
    REPLACED,
];

/// More than what `complete` has: a folder has few entries in its first level.
const BYTES_OF_COMPLETE: usize = 1 << 20;

/// Which restore it is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Way {
    /// What there was is kept.
    First,
    /// What there was is deleted, because what there was before it is still kept.
    Again,
    /// In another directory, where there was nothing.
    Apart,
    /// What was kept comes back, and what there was is deleted.
    Undo,
}

impl Word for Way {
    const ALL: &'static [Self] = &[Self::First, Self::Again, Self::Apart, Self::Undo];

    fn word(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Again => "again",
            Self::Apart => "to",
            Self::Undo => "undo",
        }
    }
}

/// What `complete` says: all that comes in is there.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Complete {
    pub(crate) way: Way,
    /// The hash of the index of the backup. Without one, it is what was kept that comes back.
    pub(crate) backup: Option<Hash>,
    /// The entries of the first level that come in.
    pub(crate) entries: Vec<String>,
}

/// In the place of the hash.
const NO_BACKUP: &str = "-";

impl Complete {
    pub(crate) fn written(&self) -> String {
        let backup = self.backup.as_ref().map_or(NO_BACKUP, Hash::as_str);
        let lines = [self.way.word(), backup].into_iter();
        let lines = lines.chain(self.entries.iter().map(String::as_str));
        lines.map(|line| format!("{line}\n")).collect()
    }

    /// Nothing, if it is not what `written` gives.
    fn read(content: &[u8]) -> Option<Self> {
        let content = std::str::from_utf8(content).ok()?.strip_suffix('\n')?;
        let mut lines = content.split('\n');
        let word = lines.next()?;
        let way = *Way::ALL.iter().find(|way| way.word() == word)?;
        let backup = match lines.next()? {
            NO_BACKUP => None,
            hash => Some(Hash::as_it_came(hash.to_owned()).ok()?),
        };
        let entries: Vec<String> = lines.map(str::to_owned).collect();
        let are_entries = entries.iter().all(|name| is_entry(name));
        let is_of_its_way = backup.is_none() == (way == Way::Undo);
        (are_entries && is_of_its_way && !entries.is_empty()).then_some(Self {
            way,
            backup,
            entries,
        })
    }
}

/// Whether something of the first level is part of its state. What this says that is not is never touched: it is of nobody, or
/// `complete` could not name it.
fn is_entry(name: &str) -> bool {
    !(NEVER_MOVED.contains(&name)
        || name == COMPLETE
        || name.is_empty()
        || name.starts_with(UNFINISHED)
        || name.contains(|one: char| one == '/' || one == NOT_TEXT || one.is_control()))
}

/// What there is in the first level, without what is of no state.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn entries(files: &Files, folder: &str) -> io::Result<Vec<String>> {
    let mut names = files.names(folder)?;
    names.retain(|name| is_entry(name));
    Ok(names)
}

/// Whether what there was before a restore is kept. An empty folder keeps nothing.
///
/// # Errors
///
/// The disk refuses to say it.
pub(crate) fn is_kept(files: &Files) -> io::Result<bool> {
    Ok(has(files, REPLACED)? && !entries(files, REPLACED)?.is_empty())
}

/// Whether a restore was cut once all that comes in was there.
///
/// # Errors
///
/// The disk refuses to say it.
pub(crate) fn is_cut(files: &Files) -> io::Result<bool> {
    Ok(has(files, &format!("{RESTORING}/{COMPLETE}"))?
        || has(files, &format!("{REPLACED}/{COMPLETE}"))?)
}

pub(crate) fn has(files: &Files, path: &str) -> io::Result<bool> {
    match found(files.disk.look(&files.at(path))) {
        // What leads to it is no folder.
        Err(failure) if failure.kind() == ErrorKind::NotADirectory => Ok(false),
        looked => Ok(looked?.is_some()),
    }
}

/// What `complete` says in `restoring`. Nothing, if it is damaged or is not there.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn read(files: &Files) -> io::Result<Option<Complete>> {
    let read = match files.read(RESTORING, COMPLETE, BYTES_OF_COMPLETE) {
        Err(failure) if is_strange(&failure) => None,
        read => read?,
    };
    Ok(read.and_then(|content| Complete::read(&content)))
}

/// Ends a restore that was cut, if there is one, and says which one it was. Whoever calls has both locks.
///
/// # Errors
///
/// The disk refuses it, and the next one goes on; or `complete` is damaged, and nothing was touched.
pub(crate) fn end(files: &Files) -> Result<Option<Complete>, OpenFailure> {
    if has(files, &format!("{REPLACED}/{COMPLETE}"))? {
        settle(files)?;
        // One that was never complete.
        discard_unfinished(files)?;
        carry(files, (STORAGE, REPLACED), (STORAGE, RESTORING))?;
    }
    let path = format!("{RESTORING}/{COMPLETE}");
    if !has(files, &path)? {
        return Ok(None);
    }
    settle(files)?;
    let complete = read(files)?.ok_or_else(|| damaged(&path))?;
    let waiting = files.names(RESTORING)?;
    let is_waiting = |name: &String| waiting.contains(name);
    // One that is missing has already come in, and then nothing of before is left.
    if complete.entries.iter().all(is_waiting) {
        take_away(files, complete.way)?;
        settle(files)?;
    }
    let present = entries(files, STORAGE)?;
    // Whatever somebody took away or put there meanwhile, two states are never mixed.
    let is_in_one = |name: &String| is_waiting(name) != present.contains(name);
    if !complete.entries.iter().all(is_in_one) {
        return Err(damaged(&path).into());
    }
    for name in complete.entries.iter().filter(|name| is_waiting(name)) {
        carry(files, (RESTORING, name), (STORAGE, name))?;
    }
    settle(files)?;
    files.disk.remove(&files.at(&path))?;
    discard_unfinished(files)?;
    Ok(Some(complete))
}

/// Leaves on disk what a step did. It goes also before the first one: a process that was killed may have left names that
/// everybody sees, and that a cut of the power would take once the next step had begun.
fn settle(files: &Files) -> io::Result<()> {
    for folder in [RESTORING, REPLACED] {
        found(files.disk.flush_folder(&files.at(folder)))?;
    }
    files.disk.flush_folder(&files.storage)
}

/// Takes away what there was before.
fn take_away(files: &Files, way: Way) -> io::Result<()> {
    let present = entries(files, STORAGE)?;
    match way {
        Way::First if !present.is_empty() => {
            if !files.has_folder(REPLACED)? {
                files.disk.make_folder(&files.at(REPLACED))?;
                files.disk.flush_folder(&files.storage)?;
            }
            for name in &present {
                carry(files, (STORAGE, name), (REPLACED, name))?;
            }
        }
        Way::Again | Way::Undo => {
            for name in &present {
                remove_whole(&*files.disk, &files.at(name))?;
            }
        }
        // There was nothing, and what somebody has put there since is not ours to delete.
        Way::First | Way::Apart => {}
    }
    Ok(())
}

/// Takes something from one folder to another.
fn carry(files: &Files, from: (&str, &str), to: (&str, &str)) -> io::Result<()> {
    let [from, to] = [from, to].map(|(folder, name)| files.at(folder).join(name));
    files.disk.move_to(&from, &to)
}

/// Deletes what a restore was bringing, if it never was complete or has already ended.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn discard_unfinished(files: &Files) -> io::Result<()> {
    if !has(files, RESTORING)? {
        return Ok(());
    }
    // That `complete` is gone is on disk before anything else goes: what is left would be taken for the whole.
    files.disk.flush_folder(&files.at(RESTORING))?;
    remove_whole(&*files.disk, &files.at(RESTORING))?;
    files.disk.flush_folder(&files.storage)
}

/// Says in `replaced` that it comes back, and brings it.
///
/// # Errors
///
/// Those of `end`.
pub(crate) fn bring_back(files: &Files) -> Result<(), OpenFailure> {
    let complete = Complete {
        way: Way::Undo,
        backup: None,
        entries: entries(files, REPLACED)?,
    };
    files.replace(REPLACED, COMPLETE, complete.written().as_bytes())?;
    end(files).map(drop)
}

/// Deletes a folder of the first level so that there is never half of one with its name.
///
/// # Errors
///
/// The disk refuses it. What is left has a name that nobody reads, and the next start deletes it.
pub(crate) fn discard(files: &Files, name: &str) -> Result<(), StoreFailure> {
    let unfinished = files
        .unfinished_name()
        .map_err(crate::refusal::unavailable)?;
    let discarded = carry(files, (STORAGE, name), (STORAGE, &unfinished))
        .and_then(|()| files.disk.flush_folder(&files.storage))
        .and_then(|()| remove_whole(&*files.disk, &files.at(&unfinished)))
        .and_then(|()| files.disk.flush_folder(&files.storage));
    discarded.map_err(crate::refusal::refused(name))
}
