//! What a refusal of the disk means: that one thing is damaged, or that the disk does not answer (STO-4.13).

use std::io::{self, ErrorKind};

use nucifraga_ports::StoreFailure;

use crate::layout::damaged;

/// The port says only that the disk does not answer.
pub(crate) fn unavailable(_: io::Error) -> StoreFailure {
    StoreFailure::Unavailable
}

/// The failure of whoever looks at what has this path. Something else in its place, or what its permissions do not let
/// read, is damage of that thing and not of the disk.
pub(crate) fn refused(path: &str) -> impl Fn(io::Error) -> StoreFailure {
    move |failure| match failure.kind() {
        ErrorKind::PermissionDenied
        | ErrorKind::NotADirectory
        | ErrorKind::IsADirectory
        | ErrorKind::DirectoryNotEmpty
        | ErrorKind::FileTooLarge => damaged(path),
        _ => unavailable(failure),
    }
}
