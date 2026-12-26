//! The storage of a configuration, and how what it refuses is told.

use std::path::Path;

use nucifraga_contracts::{Code, Identifier};
use nucifraga_ports::StoredPath;
use nucifraga_store::{
    OpenFailure, Outside, ReserveSize, Settings, SystemDisk, SystemRandomness, Taken, legible_path,
    shown_name,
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
    let settings = Settings {
        path: storage.path.clone(),
        replica,
        key: storage.key,
        reserve: RESERVE,
    };
    Taken::take(settings, outside()?).map_err(|failure| not_open(&storage.path, failure))
}

/// Why a storage does not open.
pub(crate) fn not_open(storage: &Path, failure: OpenFailure) -> Fault {
    match failure {
        OpenFailure::Locked => Fault::new(Code::StoLocked, "", STORAGE_PATH, Vec::new()),
        OpenFailure::Newer => Fault::new(Code::DelStateNewer, "", "", Vec::new()),
        // Without it, the folder is not of a storage.
        OpenFailure::Damaged(path) if path.as_str() == "format" => damaged("folder", &path),
        OpenFailure::Damaged(path) => damaged_in_use(&path),
        OpenFailure::Beside(path) => beside(&path),
        OpenFailure::Key => of_key(""),
        OpenFailure::OneKey(path) => {
            let values = vec![("path", Value::Whole(path.as_str().to_owned()))];
            Fault::new(Code::StoKey, "one-key", "", values).of_stored(&path)
        }
        OpenFailure::RestoreHalfDone => {
            Fault::new(Code::StoLocked, "restore", STORAGE_PATH, Vec::new())
        }
        OpenFailure::KeyHalfChanged => of_key("half-changed"),
        OpenFailure::RestoreCut(inside) => refused_inside("restore-cut", storage, inside),
        OpenFailure::RestoreNotCertain(inside) => refused_inside("not-certain", storage, inside),
        OpenFailure::Restoring(folder) => unavailable("access", Path::new(folder.as_str())),
        OpenFailure::KindOfDisk => unavailable("kind-of-disk", storage),
        OpenFailure::Refused(_) | OpenFailure::Unavailable => unavailable("access", storage),
    }
}

pub(crate) fn of_key(case: &str) -> Fault {
    Fault::new(Code::StoKey, case, STORAGE_KEY, Vec::new())
}

pub(crate) fn damaged(case: &str, path: &StoredPath) -> Fault {
    let values = vec![("path", Value::Whole(path.as_str().to_owned()))];
    Fault::new(Code::StoDamaged, case, "", values).of_stored(path)
}

/// Something damaged in a storage that is in use, or that was going to be. Another start or order would find again what a restore
/// left, so its way out is another one (STO-4.11).
pub(crate) fn damaged_in_use(path: &StoredPath) -> Fault {
    let case = match path.as_str() {
        "restoring" | "replaced" | "restoring/complete" | "replaced/complete" => {
            "left-by-a-restore"
        }
        _ => "item",
    };
    damaged(case, path)
}

/// Something in a place that only a restore needs, of a storage that is good: whoever restored a backup there would lose what was
/// written since (STO-4.11).
pub(crate) fn beside(path: &StoredPath) -> Fault {
    damaged("beside-a-good-storage", path)
}

/// The disk of the storage refuses something.
pub(crate) fn unavailable(case: &str, storage: &Path) -> Fault {
    let path = vec![("path", written(storage))];
    Fault::new(Code::StoUnavailable, case, STORAGE_PATH, path)
}

/// The same, with what it refused in it.
pub(crate) fn refused_inside(case: &str, storage: &Path, inside: Option<StoredPath>) -> Fault {
    let values = values_inside(storage, inside);
    Fault::new(Code::StoUnavailable, case, STORAGE_PATH, values)
}

/// A folder and what its disk refused in it. Without a path inside, it is the folder itself (TXT-1.2).
pub(crate) fn values_inside(
    folder: &Path,
    inside: Option<StoredPath>,
) -> Vec<(&'static str, Value)> {
    let inside = inside.map(|inside| Value::Written(inside.as_str().to_owned()));
    let inside = inside.unwrap_or_else(|| written(folder));
    vec![("path", written(folder)), ("inside", inside)]
}

/// That of a folder that somebody gives refuses something, or this code speaks of that folder.
pub(crate) fn of_argument(code: Code, case: &str, path: &Path) -> Fault {
    let values = vec![("path", written(path))];
    Fault::new(code, case, &shown(path), values)
}

/// A path that a person wrote, as it is told.
pub(crate) fn shown(path: &Path) -> String {
    legible_path(&shown_name(path.as_os_str()))
}

pub(crate) fn written(path: &Path) -> Value {
    Value::Written(shown(path))
}

/// A file or a folder that is not what the command expects. `argument` is the key of the text that says it.
pub(crate) fn not_expected(path: &Path, argument: &str) -> Fault {
    let admitted = Value::Text(format!("argument.{argument}"));
    let values = vec![("path", written(path)), ("admitted", admitted)];
    Fault::new(Code::DelCommand, "file", &shown(path), values)
}

/// What a command asks of the outside.
///
/// # Errors
///
/// The clock of the computer is not one.
pub(crate) fn outside() -> Result<Outside, Fault> {
    let clock = SystemClock::new().ok_or_else(Fault::inside)?;
    Ok(Outside {
        disk: Box::new(SystemDisk),
        clock: Box::new(clock),
        randomness: Box::new(SystemRandomness),
    })
}
