//! Why a storage does not open.

use std::io;

use nucifraga_contracts::Code;
use nucifraga_ports::{StoreFailure, StoredPath};

use crate::refusal::unavailable;
use crate::shown_path::shown_path;

/// Why the storage does not open.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpenFailure {
    /// Another process has it.
    Locked,
    /// A later version wrote it, and nothing of it was touched.
    Newer,
    /// This is damaged, or should be there and is not.
    Damaged(StoredPath),
    /// What a restore left does not agree in this: to go on would lose what nobody named, so nothing was touched (STO-4.11).
    LeftByRestore(StoredPath),
    /// A restore was cut, and it did not put this there: with it out of there, the restore is ended whole (STO-4.11).
    NotOfRestore(StoredPath),
    /// This is in a place that only a restore needs, and it is no folder. How the storage is, nobody has looked (STO-4.11).
    InTheWay(StoredPath),
    /// The installation key is not the one with which this was written.
    Key,
    /// It opens the others, and not this one, which is needed for everything new.
    OneKey(StoredPath),
    /// A change of the installation key was left half done, and the same change ends it (FMT-5.4).
    KeyHalfChanged,
    /// A restore was left half done, and the next start or the same order ends it (STO-4.11).
    RestoreHalfDone,
    /// The disk refused this, inside the storage, while a restore that was cut was being ended: the next start goes on. Without a
    /// path, it is the folder of the storage itself (STO-4.11).
    RestoreCut(Option<StoredPath>),
    /// The same, once all was in its place: only that is not certain on the disk.
    RestoreNotCertain(Option<StoredPath>),
    /// The disk refuses this folder, and so it is not certain that no restore was left half done there (STO-4.11).
    Restoring(StoredPath),
    /// The file system of the folder does not give two names to a file (STO-1.4).
    KindOfDisk,
    /// The disk refuses this, without which nothing is of use.
    Refused(StoredPath),
    /// The folder cannot be made, read or written.
    Unavailable,
}

impl OpenFailure {
    /// That of a folder where a restore may have been left half done.
    pub(crate) fn restoring(folder: &str) -> Self {
        shown_path(folder).map_or(Self::Unavailable, Self::Restoring)
    }

    /// The damage of what a restore left.
    pub(crate) fn left_by_restore(damage: StoreFailure) -> Self {
        match damage {
            StoreFailure::Damaged(path) => Self::LeftByRestore(path),
            failure => failure.into(),
        }
    }

    /// Something that a restore that was cut did not put there.
    pub(crate) fn not_of_restore(path: &str) -> Self {
        shown_path(path).map_or(Self::Unavailable, Self::NotOfRestore)
    }

    /// The code with which it is told.
    pub fn code(&self) -> Code {
        match self {
            Self::Locked | Self::RestoreHalfDone => Code::StoLocked,
            Self::Newer => Code::DelStateNewer,
            Self::Damaged(_)
            | Self::LeftByRestore(_)
            | Self::NotOfRestore(_)
            | Self::InTheWay(_) => Code::StoDamaged,
            Self::Key | Self::OneKey(_) | Self::KeyHalfChanged => Code::StoKey,
            Self::RestoreCut(_)
            | Self::RestoreNotCertain(_)
            | Self::Restoring(_)
            | Self::KindOfDisk
            | Self::Refused(_)
            | Self::Unavailable => Code::StoUnavailable,
        }
    }
}

impl From<StoreFailure> for OpenFailure {
    fn from(failure: StoreFailure) -> Self {
        match failure {
            StoreFailure::Damaged(path) => Self::Damaged(path),
            StoreFailure::Refused(path) => Self::Refused(path),
            StoreFailure::Unavailable | StoreFailure::TooLarge => Self::Unavailable,
        }
    }
}

impl From<io::Error> for OpenFailure {
    fn from(failure: io::Error) -> Self {
        unavailable(failure).into()
    }
}
