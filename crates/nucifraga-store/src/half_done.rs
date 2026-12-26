//! The steps with which a restore changes what there is, by whole entries of the first level, and how one that was cut goes
//! on (STO-4.10, STO-4.11). `models/restore_cut.py` cuts them after each one.

use std::ffi::{OsStr, OsString};
use std::io::{self, ErrorKind};

use nucifraga_contracts::{Hash, Word};
use nucifraga_ports::StoreFailure;

use crate::OpenFailure;
use crate::deletion::remove_whole;
use crate::files::{Files, STORAGE, UNFINISHED, found};
use crate::layout::{
    COMPLETE, COPYING, LOCK, OF_THE_SYSTEM, REPLACED, RESERVE, RESTORING, SOCKET, damaged, inside,
};
use crate::refusal::{Refused, at, is_strange};
use crate::shown_path::{encode, shown_name};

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

/// Something of the first level, which may have any name.
pub(crate) struct Entry {
    name: OsString,
    /// As `complete` says it. No two names are written the same.
    pub(crate) written: String,
}

/// A name with each control character, each byte that is not text and `%` as `%0A`.
fn encoded(name: &OsStr) -> String {
    let mut written = String::new();
    for chunk in name.as_encoded_bytes().utf8_chunks() {
        for one in chunk.valid().chars() {
            if one.is_control() || one == '%' {
                let mut bytes = [0; 4];
                encode(one.encode_utf8(&mut bytes).as_bytes(), &mut written);
            } else {
                written.push(one);
            }
        }
        encode(chunk.invalid(), &mut written);
    }
    written
}

/// Whether something of the first level is part of its state. What this says that is not is never touched.
fn is_entry(written: &str) -> bool {
    !(NEVER_MOVED.contains(&written)
        || written == COMPLETE
        || written.is_empty()
        || written.starts_with(UNFINISHED)
        || written.contains(|one: char| one == '/' || one.is_control()))
}

/// What there is in the first level, without what is of no state.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn entries(files: &Files, folder: &str) -> io::Result<Vec<Entry>> {
    let names = files.true_names(folder)?.into_iter();
    let entries = names.map(|name| Entry {
        written: encoded(&name),
        name,
    });
    Ok(entries.filter(|entry| is_entry(&entry.written)).collect())
}

fn has_entry(entries: &[Entry], written: &str) -> bool {
    entries.iter().any(|entry| entry.written == written)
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

/// Why a restore that was cut was not ended.
#[derive(Debug)]
pub(crate) enum Unended {
    /// The disk refuses something, and the next one goes on.
    Refused(Refused),
    /// `complete` is damaged, and nothing was touched.
    Damaged(StoreFailure),
}

impl From<Refused> for Unended {
    fn from(refused: Refused) -> Self {
        Self::Refused(refused)
    }
}

impl From<Unended> for OpenFailure {
    fn from(unended: Unended) -> Self {
        match unended {
            Unended::Refused(refused) => io::Error::from(refused).into(),
            Unended::Damaged(failure) => failure.into(),
        }
    }
}

/// Ends a restore that was cut, if there is one, and says which one it was. Whoever calls has both locks.
///
/// # Errors
///
/// Those of `Unended`.
pub(crate) fn end(files: &Files) -> Result<Option<Complete>, Unended> {
    let of_before = format!("{REPLACED}/{COMPLETE}");
    if has(files, &of_before).map_err(at(&of_before))? {
        settle(files)?;
        // One that was never complete.
        discard_unfinished(files)?;
        carry(
            files,
            (STORAGE, REPLACED.as_ref()),
            (STORAGE, RESTORING.as_ref()),
        )?;
    }
    let path = format!("{RESTORING}/{COMPLETE}");
    if !has(files, &path).map_err(at(&path))? {
        return Ok(None);
    }
    settle(files)?;
    let is_damaged = || Unended::Damaged(damaged(&path));
    let complete = read(files).map_err(at(&path))?.ok_or_else(is_damaged)?;
    let waiting = entries(files, RESTORING).map_err(at(RESTORING))?;
    let is_waiting = |name: &String| has_entry(&waiting, name);
    // One that is missing has already come in, and then nothing of before is left.
    if complete.entries.iter().all(is_waiting) {
        take_away(files, complete.way)?;
        settle(files)?;
    }
    let present = entries(files, STORAGE).map_err(at(STORAGE))?;
    // Whatever somebody took away or put there meanwhile, two states are never mixed.
    let is_in_one = |name: &String| is_waiting(name) != has_entry(&present, name);
    if !complete.entries.iter().all(is_in_one) {
        return Err(is_damaged());
    }
    let comes_in = |entry: &&Entry| complete.entries.contains(&entry.written);
    for Entry { name, .. } in waiting.iter().filter(comes_in) {
        carry(files, (RESTORING, name), (STORAGE, name))?;
    }
    settle(files)?;
    files.disk.remove(&files.at(&path)).map_err(at(&path))?;
    discard_unfinished(files)?;
    Ok(Some(complete))
}

/// Leaves on disk what a step did. It goes also before the first one: a process that was killed may have left names that
/// everybody sees, and that a cut of the power would take once the next step had begun.
fn settle(files: &Files) -> Result<(), Refused> {
    for folder in [RESTORING, REPLACED] {
        found(files.disk.flush_folder(&files.at(folder))).map_err(at(folder))?;
    }
    files.flush_storage()
}

/// Takes away what there was before.
fn take_away(files: &Files, way: Way) -> Result<(), Refused> {
    let present = entries(files, STORAGE).map_err(at(STORAGE))?;
    match way {
        Way::First if !present.is_empty() => {
            if !files.has_folder(REPLACED).map_err(at(REPLACED))? {
                let made = files.disk.make_folder(&files.at(REPLACED));
                made.map_err(at(REPLACED))?;
                files.flush_storage()?;
            }
            for Entry { name, .. } in &present {
                carry(files, (STORAGE, name), (REPLACED, name))?;
            }
        }
        Way::Again | Way::Undo => {
            for Entry { name, .. } in &present {
                let removed = remove_whole(&*files.disk, &files.storage.join(name));
                removed.map_err(at(&shown_name(name)))?;
            }
        }
        // There was nothing, and what somebody has put there since is not ours to delete.
        Way::First | Way::Apart => {}
    }
    Ok(())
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
/// The disk refuses it.
pub(crate) fn discard_unfinished(files: &Files) -> Result<(), Refused> {
    if !settle_unfinished(files).map_err(at(RESTORING))? {
        return Ok(());
    }
    remove_whole(&*files.disk, &files.at(RESTORING)).map_err(at(RESTORING))?;
    // Each folder is flushed after each step (STO-4.10).
    files.flush_storage()
}

/// Whether there is something that a restore was bringing. If there is, that `complete` is gone is on disk before anything
/// else goes: what is left would be taken for the whole.
///
/// # Errors
///
/// The disk refuses it, and a cut of the power may bring `complete` back.
pub(crate) fn settle_unfinished(files: &Files) -> io::Result<bool> {
    let is_there = has(files, RESTORING)?;
    if is_there {
        files.disk.flush_folder(&files.at(RESTORING))?;
    }
    Ok(is_there)
}

/// Says in `replaced` that it comes back. From then on, `end` brings it.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn say_that_it_comes_back(files: &Files) -> io::Result<()> {
    let entries = entries(files, REPLACED)?.into_iter();
    let complete = Complete {
        way: Way::Undo,
        backup: None,
        entries: entries.map(|entry| entry.written).collect(),
    };
    files.replace(REPLACED, COMPLETE, complete.written().as_bytes())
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
    let discarded = set_aside(files, name, &unfinished)
        .map_err(io::Error::from)
        .and_then(|()| remove_whole(&*files.disk, &files.at(&unfinished)))
        .and_then(|()| files.disk.flush_folder(&files.storage));
    discarded.map_err(crate::refusal::refused(name))
}

/// Gives a folder of the first level a name that nobody reads.
///
/// # Errors
///
/// The disk refuses it, and it has one of the two names.
pub(crate) fn set_aside(files: &Files, name: &str, unfinished: &str) -> Result<(), Refused> {
    let [from, to] = [name, unfinished].map(|name| (STORAGE, name.as_ref()));
    carry(files, from, to)?;
    files.flush_storage()
}
