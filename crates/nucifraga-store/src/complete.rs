//! What `complete` says, and what the first level of a storage has that comes in or goes out with a restore (STO-4.10).

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::io;

use nucifraga_contracts::{Hash, Word};

use crate::files::{Files, UNFINISHED};
use crate::layout::{
    COMPLETE, COPYING, HASH_OF_INDEX, INDEX, LOCK, OF_THE_SYSTEM, REPLACED, RESERVE, RESTORING,
    SOCKET, inside,
};
use crate::refusal::at;
use crate::shown_path::encode;
use crate::stopped::Stopped;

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
    fn written(&self) -> String {
        let backup = self.backup.as_ref().map_or(NO_BACKUP, Hash::as_str);
        let lines = [self.way.word(), backup].into_iter();
        let lines = lines.chain(self.entries.iter().map(String::as_str));
        lines.map(|line| format!("{line}\n")).collect()
    }

    /// Writes it in the folder that comes in. From then on, `carry_on` brings it.
    ///
    /// # Errors
    ///
    /// The disk refuses it. Unless it is for lack of room, it may be written.
    pub(crate) fn put(&self, files: &Files, folder: &str) -> Result<(), Stopped> {
        let path = inside(folder, COMPLETE);
        let written = files.exchange(folder, COMPLETE, self.written().as_bytes());
        written.map_err(at(&path))?;
        let flushed = files.disk.flush_folder(&files.at(folder));
        // It has its name, so that there is no room says nothing.
        flushed.map_err(|failure| Stopped::Unbegun(at(folder)(failure).path()))
    }

    /// Whether every entry that comes in is one of these.
    pub(crate) fn are_all_in(&self, entries: &[Entry]) -> bool {
        let names = names(entries);
        self.entries
            .iter()
            .all(|name| names.contains(name.as_str()))
    }

    /// The first entry that comes in and is neither waiting nor in its place; or, if there is none, that is in both.
    pub(crate) fn not_in_one(&self, waiting: &[Entry], present: &[Entry]) -> Option<&str> {
        let [waiting, present] = [waiting, present].map(names);
        let mut mine = self.entries.iter().map(String::as_str);
        let nowhere = |name: &&str| !waiting.contains(name) && !present.contains(name);
        let twice = |name: &&str| waiting.contains(name) && present.contains(name);
        mine.clone().find(nowhere).or_else(|| mine.find(twice))
    }

    /// The first of these that it does not name. The index of a backup waits with what comes in, and stays there.
    pub(crate) fn unnamed<'a>(&self, waiting: &'a [Entry]) -> Option<&'a Entry> {
        let mine: BTreeSet<&str> = self.entries.iter().map(String::as_str).collect();
        let is_index = |name| self.way != Way::Undo && [INDEX, HASH_OF_INDEX].contains(&name);
        let mut waiting = waiting.iter();
        waiting.find(|entry| {
            let name = entry.written.as_str();
            !mine.contains(name) && !is_index(name)
        })
    }

    /// Which of these come in.
    pub(crate) fn of_these<'a>(&self, entries: &'a [Entry]) -> impl Iterator<Item = &'a Entry> {
        let mine: BTreeSet<&str> = self.entries.iter().map(String::as_str).collect();
        let entries = entries.iter();
        entries.filter(move |entry| mine.contains(entry.written.as_str()))
    }

    /// Nothing, if it is not what `written` gives.
    pub(crate) fn of(content: &[u8]) -> Option<Self> {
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
    pub(crate) name: OsString,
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

/// The first of these that is also among the others.
pub(crate) fn in_both<'a>(entries: &'a [Entry], others: &[Entry]) -> Option<&'a Entry> {
    let others = names(others);
    let mut entries = entries.iter();
    entries.find(|entry| others.contains(entry.written.as_str()))
}

/// The names of some entries as `complete` says them. There may be many, so each one is looked for without going through all.
fn names(entries: &[Entry]) -> BTreeSet<&str> {
    entries.iter().map(|entry| entry.written.as_str()).collect()
}
