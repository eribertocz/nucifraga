//! What a refusal of the disk means: that one thing is damaged, or that the storage does not answer (STO-4.13).

use std::io::{self, ErrorKind};

use nucifraga_ports::StoreFailure;

use crate::files::Files;
use crate::layout::damaged;

/// What the disk refuses, with the path of what it refuses.
#[derive(Debug)]
pub(crate) struct Refused {
    path: String,
    failure: io::Error,
}

/// The refusal of what has this path.
pub(crate) fn at(path: &str) -> impl Fn(io::Error) -> Refused {
    move |failure| Refused {
        path: path.to_owned(),
        failure,
    }
}

impl Refused {
    /// Whether it is for lack of room, which the reserve can give.
    pub(crate) fn is_full(&self) -> bool {
        is_full(&self.failure)
    }

    /// Whatever the reason is, it is damage of that thing, if the storage as a whole answers. That there is no room is of
    /// nobody.
    pub(crate) fn told(&self, files: &Files) -> StoreFailure {
        let Self { path, failure } = self;
        match strange(path, failure) {
            Some(damaged) => damaged,
            None if !comes_from_full(failure) && files.answers() => damaged(path),
            None => StoreFailure::Unavailable,
        }
    }
}

/// The failure of whoever touches what has this path.
pub(crate) fn refused(files: &Files, path: &str) -> impl Fn(io::Error) -> StoreFailure {
    move |failure| at(path)(failure).told(files)
}

/// The port says only that the storage does not answer.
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

/// Also of a file that was already in its place, for which there is no second time.
fn comes_from_full(failure: &io::Error) -> bool {
    let inside = failure.get_ref().and_then(|inside| inside.downcast_ref());
    is_full(failure) || inside.is_some_and(is_full)
}

pub(crate) fn is_full(failure: &io::Error) -> bool {
    matches!(
        failure.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    )
}
