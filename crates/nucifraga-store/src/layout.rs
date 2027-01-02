//! The paths of the storage (FMT-3.1).

use nucifraga_contracts::{Hash, Identifier, Text, Word, form};
use nucifraga_ports::{EventNumber, StoreFailure, StoredPath, StreamName};

use crate::files::STORAGE;
use crate::shown_path::shown_path;

pub(crate) const FORMAT: &str = "format";
pub(crate) const INSTALLATION: &str = "installation";
pub(crate) const LOCK: &str = "lock";
/// A folder.
pub(crate) const RESERVE: &str = "reserve";
pub(crate) const STREAMS: &str = "streams";
pub(crate) const BLOBS: &str = "blobs";
pub(crate) const KEYS: &str = "keys";
/// The folder of the keys that are of no person.
pub(crate) const KEYS_OF_NOBODY: &str = "keys/_";
/// The name of the key with which persons are named, in that folder.
pub(crate) const NAMES: &str = "names";
/// While the installation key changes (FMT-5.4).
pub(crate) const CHANGING: &str = "changing";
/// Whoever makes a backup shares it, and whoever changes what a backup would copy has it alone (STO-4.1).
pub(crate) const COPYING: &str = "copying";
/// Only in a backup: its index, which is written last (STO-4.1).
pub(crate) const INDEX: &str = "backup.json";
/// Only in a backup: the hash of its index (STO-4.2).
pub(crate) const HASH_OF_INDEX: &str = "backup.sha256";
/// Folders of a restore: what comes in, until all of it is there, and what there was before (STO-4.10).
pub(crate) const RESTORING: &str = "restoring";
pub(crate) const REPLACED: &str = "replaced";
/// In one of those two: how the restore that is half done ends.
pub(crate) const COMPLETE: &str = "complete";
/// Where the commands reach a service that runs (STO-1.8).
pub(crate) const SOCKET: &str = "socket";
/// What a system puts in the first level of a disk. Nobody opens it.
pub(crate) const OF_THE_SYSTEM: &str = "lost+found";
/// Signs of life of each replica.
pub(crate) const MARKS: &str = "marks";
/// In the folder of a chain of `audit`, before the number of the last event that it lost: where it begins (FMT-4.4).
const CHECKPOINT: &str = "checkpoint-";
/// In the folder of a stream: it is being deleted.
pub(crate) const GONE: &str = "gone";

const DIGITS_OF_A_BATCH: usize = 12;

/// `keys/<owner>/<id>`: a key is named by its path, also inside what it closes.
pub(crate) type KeyPath = Text<form::KeyPath, 0, 200>;

/// Keys that follow one another, each one with its number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Series {
    /// `company-<n>`.
    Company,
    /// `person-<n>`.
    Person,
}

impl Series {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Company => "company",
            Self::Person => "person",
        }
    }

    pub(crate) fn name(self, number: u64) -> String {
        format!("{}-{number}", self.word())
    }

    /// The number of a key, if this is the name of one of the series.
    pub(crate) fn number(self, name: &str) -> Option<u64> {
        let number = name.strip_prefix(self.word())?.strip_prefix('-')?;
        let number = number.parse().ok()?;
        (self.name(number) == name).then_some(number)
    }

    /// The greatest number of these names.
    pub(crate) fn last(self, names: &[String]) -> Option<u64> {
        names.iter().filter_map(|name| self.number(name)).max()
    }
}

/// The path of what has this name in a folder, which may be that of the storage itself.
pub(crate) fn inside(folder: &str, name: &str) -> String {
    if folder == STORAGE {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// `keys/<owner>`.
pub(crate) fn keys(owner: &Identifier) -> String {
    format!("{KEYS}/{}", owner.as_str())
}

/// Whether a key opens another system, so that no backup holds it (STO-4.1).
pub(crate) fn is_never_copied(key: &KeyPath) -> bool {
    let (folder, name) = place_of_key(key);
    let start = if folder == KEYS_OF_NOBODY {
        "secrets-"
    } else {
        "grant-"
    };
    name.starts_with(start)
}

/// The key with this name in a folder of keys. Nothing, if it is not the name of one.
pub(crate) fn key(folder: &str, name: &str) -> Option<KeyPath> {
    KeyPath::as_it_came(format!("{folder}/{name}")).ok()
}

/// The folder of a key and its name there.
pub(crate) fn place_of_key(key: &KeyPath) -> (&str, &str) {
    key.as_str().rsplit_once('/').unwrap_or_default()
}

/// `streams/<kind>/<id>`.
pub(crate) fn stream(name: &StreamName) -> String {
    of_stream(STREAMS, name)
}

/// `blobs/<kind>/<id>`.
pub(crate) fn blobs(name: &StreamName) -> String {
    of_stream(BLOBS, name)
}

/// `blobs/<kind>/<id>/<sha256>`.
pub(crate) fn blob(stream: &StreamName, name: &Hash) -> String {
    format!("{}/{}", blobs(stream), name.as_str())
}

/// The name of a batch, by the number of its first event.
pub(crate) fn batch(from: EventNumber) -> String {
    format!("{:0DIGITS_OF_A_BATCH$}", from.get())
}

/// The number of a batch, if this is the name of one.
pub(crate) fn number_of_batch(name: &str) -> Option<EventNumber> {
    let number = EventNumber::new(name.parse().ok()?).ok()?;
    (batch(number) == name).then_some(number)
}

/// The name of a checkpoint of `audit`, by the number of the last event that the chain lost.
pub(crate) fn checkpoint(last: EventNumber) -> String {
    format!("{CHECKPOINT}{}", batch(last))
}

/// The number of a checkpoint, if this is the name of one.
pub(crate) fn number_of_checkpoint(name: &str) -> Option<EventNumber> {
    number_of_batch(name.strip_prefix(CHECKPOINT)?)
}

/// That what has this path is damaged, or is missing.
pub(crate) fn damaged(path: &str) -> StoreFailure {
    of_path(path, StoreFailure::Damaged)
}

/// A failure of what has this path.
pub(crate) fn of_path(path: &str, failure: fn(StoredPath) -> StoreFailure) -> StoreFailure {
    shown_path(path).map_or(StoreFailure::Unavailable, failure)
}

#[cfg(test)]
pub(crate) fn path(text: &str) -> StoredPath {
    StoredPath::ours(text).unwrap()
}

fn of_stream(what: &str, name: &StreamName) -> String {
    format!("{what}/{}/{}", name.kind.word(), name.id.as_str())
}
