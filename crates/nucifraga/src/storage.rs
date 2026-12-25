//! The storage of a configuration, and how what it refuses is told.

use std::path::Path;

use nucifraga_contracts::{Code, Identifier};
use nucifraga_ports::StoredPath;
use nucifraga_store::{
    OpenFailure, Outside, ReserveSize, Settings, SystemDisk, SystemRandomness, Taken,
};

use crate::answer::Fault;
use crate::clock::SystemClock;
use crate::configuration::{STORAGE_KEY, STORAGE_PATH, Storage};
use crate::texts::Value;

/// What is kept for the last acts of a full disk (STO-1.10).
const RESERVE: ReserveSize = ReserveSize {
    bytes: 64 << 20,
    files: 1_024,
    last_files: 16,
    last_bytes: 64 << 10,
};

/// Takes the storage of a configuration for this replica, on the disk of the computer.
///
/// # Errors
///
/// It does not let itself be taken.
pub(crate) fn take(storage: Storage, replica: Identifier) -> Result<Taken, Fault> {
    let clock = SystemClock::new();
    let clock = clock.ok_or_else(|| unavailable("access", &storage.path))?;
    let settings = Settings {
        path: storage.path.clone(),
        replica,
        key: storage.key,
        reserve: RESERVE,
    };
    let outside = Outside {
        disk: Box::new(SystemDisk),
        clock: Box::new(clock),
        randomness: Box::new(SystemRandomness),
    };
    Taken::take(settings, outside).map_err(|failure| not_open(&storage.path, failure))
}

/// Why a storage does not open.
pub(crate) fn not_open(storage: &Path, failure: OpenFailure) -> Fault {
    match failure {
        OpenFailure::Locked => Fault::new(Code::StoLocked, "", STORAGE_PATH, Vec::new()),
        OpenFailure::Newer => Fault::new(Code::DelStateNewer, "", "", Vec::new()),
        // Without it, the folder is not of a storage.
        OpenFailure::Damaged(path) if path.as_str() == "format" => damaged("folder", &path),
        OpenFailure::Damaged(path) => damaged("item", &path),
        OpenFailure::Key => of_key(""),
        OpenFailure::KeyHalfChanged => of_key("half-changed"),
        OpenFailure::KindOfDisk => unavailable("kind-of-disk", storage),
        OpenFailure::Unavailable => unavailable("access", storage),
    }
}

pub(crate) fn of_key(case: &str) -> Fault {
    Fault::new(Code::StoKey, case, STORAGE_KEY, Vec::new())
}

pub(crate) fn damaged(case: &str, path: &StoredPath) -> Fault {
    let values = vec![("path", Value::Whole(path.as_str().to_owned()))];
    Fault::new(Code::StoDamaged, case, "", values).of_stored(path)
}

pub(crate) fn unavailable(case: &str, storage: &Path) -> Fault {
    let path = Value::Written(storage.to_string_lossy().into_owned());
    Fault::new(
        Code::StoUnavailable,
        case,
        STORAGE_PATH,
        vec![("path", path)],
    )
}
