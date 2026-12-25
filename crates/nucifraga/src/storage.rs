//! How what the storage refuses is told.

use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_ports::StoredPath;
use nucifraga_store::OpenFailure;

use crate::answer::Fault;
use crate::configuration::{STORAGE_KEY, STORAGE_PATH};
use crate::texts::Value;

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
