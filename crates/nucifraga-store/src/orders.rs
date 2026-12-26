//! What is asked of a backup, of whoever checks one and of a restore, and what each one answers (STO-4.1, STO-4.2, STO-4.10,
//! STO-4.11).

use std::io;
use std::path::PathBuf;

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::{StoreFailure, StoredPath};

use crate::cipher::InstallationKey;
use crate::refusal::{Refused, is_full};
use crate::{Damage, OpenFailure};

/// What is copied, and where.
pub struct BackupOrder<'a> {
    /// Where the storage is.
    pub storage: PathBuf,
    /// The key with which it was written.
    pub key: &'a InstallationKey,
    /// An empty folder, or one that does not exist and is made.
    pub destination: PathBuf,
    /// What is done with what is damaged.
    pub damage: Damage,
}

/// A backup that is complete.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Made {
    /// How many bytes it has.
    pub size: u64,
    /// How many things of it were damaged.
    pub damaged: usize,
    /// What is of nobody, and so is not in it (STO-4.12).
    pub not_copied: Vec<StoredPath>,
}

/// Why there is no backup. What had been written of it was deleted, unless `Left` says something else.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackupFailure {
    /// The storage does not let itself be copied.
    Storage(OpenFailure),
    /// These cannot be copied, and the backup would not be a faithful copy.
    Unfit(Vec<Unfit>),
    /// The destination has something.
    NotEmpty,
    /// There is no room in the destination.
    Full,
    /// The destination is not written.
    Destination,
    /// It was not made for this reason, and these files that had been written could not be deleted.
    Left {
        /// Why it was not made.
        reason: Box<BackupFailure>,
        /// The files, by their path in the destination.
        files: Vec<StoredPath>,
    },
}

/// Something that cannot be copied as it should be.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Unfit {
    /// It is damaged, and without it no backup serves.
    Essential(StoredPath),
    /// It is damaged.
    Damaged(StoredPath),
    /// The disk does not give it, which may pass.
    Refused(StoredPath),
    /// The same, of something without which no backup serves.
    RefusedEssential(StoredPath),
}

impl From<OpenFailure> for BackupFailure {
    fn from(failure: OpenFailure) -> Self {
        Self::Storage(failure)
    }
}

impl From<StoreFailure> for BackupFailure {
    fn from(failure: StoreFailure) -> Self {
        match failure {
            // A whole folder of streams or of keys: nobody would know what is left out.
            StoreFailure::Refused(path) => Self::Unfit(vec![Unfit::RefusedEssential(path)]),
            failure => Self::Storage(failure.into()),
        }
    }
}

/// The failure of whoever writes in the destination.
impl From<io::Error> for BackupFailure {
    fn from(failure: io::Error) -> Self {
        if is_full(&failure) {
            Self::Full
        } else {
            Self::Destination
        }
    }
}

impl From<Refused> for BackupFailure {
    fn from(refused: Refused) -> Self {
        io::Error::from(refused).into()
    }
}

/// A backup that serves.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Verified {
    /// When it was begun.
    pub at: UtcInstant,
    /// What was already damaged when it was made.
    pub damaged: Vec<StoredPath>,
}

/// Why a backup does not serve.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VerifyFailure {
    /// It is no folder that can be read.
    NoFolder,
    /// A later version made it.
    Newer,
    /// The disk does not give something of it, which may pass.
    Unavailable,
    /// These are missing, are not what they were, or were not there.
    Damaged(Vec<StoredPath>),
}

impl From<StoreFailure> for VerifyFailure {
    fn from(failure: StoreFailure) -> Self {
        match failure {
            // As something else in the place of a folder.
            StoreFailure::Damaged(path) => Self::Damaged(vec![path]),
            _ => Self::Unavailable,
        }
    }
}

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
    /// What is no longer needed and the disk does not let go. The next start deletes it.
    pub left: Vec<StoredPath>,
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
    /// What is no longer needed and the disk does not let go. The next start deletes it.
    pub left: Vec<StoredPath>,
}

/// What there was before a restore is no longer kept.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Accepted {
    /// Whether one that had been cut was ended first.
    pub is_resumed: Resumed,
    /// What is no longer needed and the disk does not let go. The next start deletes it.
    pub left: Vec<StoredPath>,
}

/// Whether an order ended first a restore that had been cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resumed {
    /// There was none.
    Nothing,
    /// It did.
    Restore,
}

/// An order of `restore` that was not done.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unrestored {
    /// Why.
    pub reason: RestoreFailure,
    /// Whether one that had been cut was ended first.
    pub is_resumed: Resumed,
    /// What is left of that one and the disk does not let go. The next start deletes it.
    pub left: Vec<StoredPath>,
}

/// The moment that an order of `restore` had reached when the disk refused something (STO-4.11).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Moment {
    /// What was asked had changed nothing: what there was is in its place.
    NotRestored,
    /// The same, but an earlier restore had been cut, and it was finished.
    NotBegun,
    /// Something was moved or deleted. The same order or the next start ends it.
    Cut,
    /// All is in its place, and only that is not certain on the disk.
    NotCertain,
    /// It is not certain that what there was before is no longer kept.
    NotAccepted,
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
    /// The disk refused this, inside the folder where it was restored, and at which moment. Without a path, it is that folder
    /// itself.
    Refused(Moment, Option<StoredPath>),
}
