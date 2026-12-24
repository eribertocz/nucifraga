//! What a refusal of the disk means: that one thing is damaged, or that the disk does not answer (STO-4.13).

use std::io::{self, ErrorKind};

use nucifraga_ports::StoreFailure;

use crate::files::Files;
use crate::layout::damaged;

/// The port says only that the disk does not answer.
pub(crate) fn unavailable(_: io::Error) -> StoreFailure {
    StoreFailure::Unavailable
}

/// That what has this path is damaged, if the disk refuses it because there is something else in its place, or because its
/// permissions do not admit it.
pub(crate) fn strange(path: &str, failure: &io::Error) -> Option<StoreFailure> {
    let is_strange = matches!(
        failure.kind(),
        ErrorKind::PermissionDenied
            | ErrorKind::NotADirectory
            | ErrorKind::IsADirectory
            | ErrorKind::DirectoryNotEmpty
            | ErrorKind::FileTooLarge
    );
    is_strange.then(|| damaged(path))
}

/// The failure of whoever writes in what has this path.
pub(crate) fn not_written(path: &str) -> impl Fn(io::Error) -> StoreFailure {
    move |failure| strange(path, &failure).unwrap_or(StoreFailure::Unavailable)
}

/// The failure of whoever reads what has this path. If the storage is still there and only this is not read, that part of
/// the disk fails, and it is damage too.
pub(crate) fn not_read(files: &Files, path: &str) -> impl Fn(io::Error) -> StoreFailure {
    move |failure| {
        if strange(path, &failure).is_some() || files.is_there().is_ok() {
            damaged(path)
        } else {
            StoreFailure::Unavailable
        }
    }
}

pub(crate) fn is_full(failure: &io::Error) -> bool {
    matches!(
        failure.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    )
}
