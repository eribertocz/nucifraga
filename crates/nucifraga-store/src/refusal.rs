//! What a refusal of the disk means: that one thing is damaged, or that it is refused (STO-4.13).

use std::io::{self, ErrorKind};

use nucifraga_ports::{StoreFailure, StoredPath};

use crate::layout::{damaged, inside, of_path};
use crate::shown_path::shown_path;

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

impl From<Refused> for io::Error {
    fn from(refused: Refused) -> Self {
        refused.failure
    }
}

impl Refused {
    /// Its path. Nothing, if it is the storage itself.
    pub(crate) fn path(&self) -> Option<StoredPath> {
        shown_path(&self.path).filter(|path| !path.as_str().is_empty())
    }

    /// The same, of a path inside this folder.
    pub(crate) fn inside(self, folder: &str) -> Self {
        let path = if self.path.is_empty() {
            folder.to_owned()
        } else {
            inside(folder, &self.path)
        };
        Self { path, ..self }
    }

    /// Whether it is for lack of room, which the reserve can give.
    pub(crate) fn is_full(&self) -> bool {
        is_full(&self.failure)
    }

    /// The damage, if something else is in the place of a file or of a folder of the storage: it does not pass (STO-4.13).
    pub(crate) fn damage(&self) -> Option<StoreFailure> {
        let is_another_thing = matches!(
            self.failure.kind(),
            ErrorKind::NotADirectory | ErrorKind::IsADirectory
        );
        let path = self.path().filter(|_| is_another_thing);
        path.map(StoreFailure::Damaged)
    }

    /// Whether the file system does not have what was asked of it.
    pub(crate) fn is_unsupported(&self) -> bool {
        self.failure.kind() == ErrorKind::Unsupported
    }

    /// Something else in the place of a file is damage. What the disk refuses for any other reason is not, because it may
    /// pass. That there is no room is of nobody, and that something is not found is of the whole storage, which is no longer
    /// there: whoever looks for one thing is not refused because it does not exist.
    pub(crate) fn told(&self) -> StoreFailure {
        let Self { path, failure } = self;
        if comes_from_full(failure) || failure.kind() == ErrorKind::NotFound {
            StoreFailure::Unavailable
        } else if is_strange(failure) {
            damaged(path)
        } else {
            of_path(path, StoreFailure::Refused)
        }
    }
}

/// The failure of whoever touches what has this path.
pub(crate) fn refused(path: &str) -> impl Fn(io::Error) -> StoreFailure {
    move |failure| at(path)(failure).told()
}

/// The port says only that the storage does not answer.
pub(crate) fn unavailable(_: io::Error) -> StoreFailure {
    StoreFailure::Unavailable
}

/// Whether there is something else in the place of a file or of a folder.
pub(crate) fn is_strange(failure: &io::Error) -> bool {
    matches!(
        failure.kind(),
        ErrorKind::NotADirectory
            | ErrorKind::IsADirectory
            | ErrorKind::DirectoryNotEmpty
            | ErrorKind::FileTooLarge
    )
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
