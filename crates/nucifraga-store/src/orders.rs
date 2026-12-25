//! What is asked of a restore and what it answers (STO-4.10, STO-4.11).

use std::io;
use std::path::PathBuf;

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::{StoreFailure, StoredPath};

use crate::OpenFailure;
use crate::cipher::InstallationKey;
use crate::refusal::{is_full, unavailable};
use crate::verify::VerifyFailure;

/// What is restored, and where.
pub struct RestoreOrder<'a> {
    /// The folder of the backup.
    pub source: PathBuf,
    /// The key with which it was written.
    pub key: &'a InstallationKey,
    /// Where it goes.
    pub place: Place,
}

/// Where a backup is restored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Place {
    /// In the place of the storage.
    Storage {
        /// Where it is.
        path: PathBuf,
        /// What is done if the state of before another restore is still kept.
        kept: Kept,
    },
    /// In another directory, which is empty or does not exist.
    Apart(PathBuf),
}

/// What a restore does if what there was before another one is still kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kept {
    /// It is refused.
    Prevents,
    /// It stays, and what there is now is deleted: whoever asks for it has a copy.
    Stays,
}

/// How a restore ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Restored {
    /// When the backup was begun.
    pub at: UtcInstant,
    /// What was already damaged when it was made.
    pub damaged: Vec<StoredPath>,
    /// Whether one that had been cut was ended first.
    pub is_resumed: Resumed,
    /// What is kept of the state of before.
    pub before: Before,
}

/// What is kept of what there was before a restore. It never decides how one ended: that is known when this is looked at.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Before {
    /// Nothing.
    Nothing,
    /// All of it, and it has so many bytes.
    Bytes(u64),
    /// The disk does not say how much it takes, nor always whether it is there.
    Unknown,
}

/// What there was before a restore is back.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Undone {
    /// The keys that were already damaged or did not open.
    pub closed: Vec<StoredPath>,
    /// Whether one that had been cut was ended first.
    pub is_resumed: Resumed,
}

/// Whether an order ended first a restore that had been cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resumed {
    /// There was none.
    Nothing,
    /// It did.
    Restore,
}

/// Why an order of `restore` did not do it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RestoreFailure {
    /// The backup does not serve.
    Backup(VerifyFailure),
    /// The place does not let itself be used, or the installation key does not open what would come in.
    Storage(OpenFailure),
    /// What there was before another restore is still kept.
    RestoredBefore,
    /// Nothing is kept from before a restore.
    NothingKept,
    /// The directory has something.
    NotEmpty,
    /// There is no room.
    Full,
    /// The disk failed, and it was left half done: the same order or the next start ends it.
    Cut,
}

impl From<VerifyFailure> for RestoreFailure {
    fn from(failure: VerifyFailure) -> Self {
        Self::Backup(failure)
    }
}

impl From<OpenFailure> for RestoreFailure {
    fn from(failure: OpenFailure) -> Self {
        Self::Storage(failure)
    }
}

impl From<StoreFailure> for RestoreFailure {
    fn from(failure: StoreFailure) -> Self {
        Self::Storage(failure.into())
    }
}

impl From<io::Error> for RestoreFailure {
    fn from(failure: io::Error) -> Self {
        if is_full(&failure) {
            Self::Full
        } else {
            unavailable(failure).into()
        }
    }
}
