//! What is read of the folders. Nothing here writes.

use std::ffi::OsString;
use std::fs;
use std::io::{ErrorKind, Read};
use std::path::Path;

use crate::hash::Hash;

/// What there is where something is looked for.
pub(crate) enum Found<T> {
    Nothing,
    /// There is something, and it cannot be read or is not what it should be.
    Unreadable,
    Whole(T),
}

impl<T> Found<T> {
    fn of(read: std::io::Result<T>) -> Self {
        match read {
            Ok(whole) => Self::Whole(whole),
            Err(error) if error.kind() == ErrorKind::NotFound => Self::Nothing,
            Err(_) => Self::Unreadable,
        }
    }

    /// What is inside, if it is what it should be.
    pub(crate) fn and_then<U>(self, inside: impl FnOnce(T) -> Option<U>) -> Found<U> {
        match self {
            Self::Nothing => Found::Nothing,
            Self::Unreadable => Found::Unreadable,
            Self::Whole(whole) => inside(whole).map_or(Found::Unreadable, Found::Whole),
        }
    }
}

/// The bytes of a file. No link is followed, as in the storage (STO-1.4), and what is not a file is not opened.
pub(crate) fn file(path: &Path) -> Found<Vec<u8>> {
    let is_file =
        Found::of(fs::symlink_metadata(path)).and_then(|about| about.is_file().then_some(()));
    match is_file {
        Found::Nothing => Found::Nothing,
        Found::Unreadable => Found::Unreadable,
        Found::Whole(()) => Found::of(fs::File::open(path).and_then(|mut file| {
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            Ok(bytes)
        })),
    }
}

/// The names that a folder has inside, in order, without those that every reader ignores (STO-1.4).
pub(crate) fn names(folder: &Path) -> Found<Vec<OsString>> {
    let read = fs::read_dir(folder).and_then(|entries| {
        let names = entries.map(|entry| entry.map(|entry| entry.file_name()));
        names.collect::<std::io::Result<Vec<_>>>()
    });
    Found::of(read).and_then(|mut names| {
        names.retain(|name| !name.to_string_lossy().starts_with(".tmp-"));
        names.sort();
        Some(names)
    })
}

/// What follows the line of an object, if the line is the hash of it (FMT-3.9).
pub(crate) fn proved(object: &[u8]) -> Option<&[u8]> {
    let (line, rest) = object.split_at_checked(65)?;
    let digits = std::str::from_utf8(line).ok()?.strip_suffix('\n')?;
    (Hash::of_digits(digits)? == Hash::of_bytes(rest)).then_some(rest)
}
