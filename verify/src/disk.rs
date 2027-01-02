//! What is read of the folders. Nothing here writes.

use std::ffi::OsString;
use std::fs;
use std::io::{Error, ErrorKind, Read, Result as Done};
use std::path::{Path, PathBuf};

use crate::hash::Hash;
use crate::words::file_name;

/// What there is where something is looked for.
pub(crate) enum Found<T> {
    Nothing,
    /// There is something, and it is not what it should be.
    Unreadable,
    Whole(T),
}

/// The disk or the system did not let this path, inside its folder, be read: a permission, a part that fails. It is no
/// damage, because it may pass, and nobody knows what there is (STO-4.13).
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Refused(pub(crate) String);

impl Refused {
    fn of(path: &Path) -> Self {
        Self(file_name(path.as_os_str()).replace('\\', "/"))
    }
}

impl<T> Found<T> {
    /// What is inside, if it is what it should be.
    pub(crate) fn and_then<U>(self, inside: impl FnOnce(T) -> Option<U>) -> Found<U> {
        match self {
            Self::Nothing => Found::Nothing,
            Self::Unreadable => Found::Unreadable,
            Self::Whole(whole) => inside(whole).map_or(Found::Unreadable, Found::Whole),
        }
    }
}

/// The bytes of a file by its path inside a folder. What is not a file is not opened.
pub(crate) fn file(folder: &Path, path: &Path) -> Result<Found<Vec<u8>>, Refused> {
    look(
        folder,
        path,
        |about| about.is_file(),
        |file| {
            let mut bytes = Vec::new();
            fs::File::open(file)?.read_to_end(&mut bytes)?;
            Ok(bytes)
        },
    )
}

/// The names that a folder inside another one has, in order, without those that every reader ignores (STO-1.4).
pub(crate) fn names(folder: &Path, path: &Path) -> Result<Found<Vec<OsString>>, Refused> {
    look(
        folder,
        path,
        |about| about.is_dir(),
        |place| {
            let names = fs::read_dir(place)?.map(|entry| entry.map(|entry| entry.file_name()));
            let mut names = names.collect::<Done<Vec<_>>>()?;
            names.retain(|name| !name.to_string_lossy().starts_with(".tmp-"));
            names.sort();
            Ok(names)
        },
    )
}

/// Reads what is in a path, if it is of its kind. No link is followed from the folder on, neither in its place nor in that
/// of a folder on the way (STO-1.4). A link has a kind of its own, so it is neither a file nor a folder.
fn look<T>(
    folder: &Path,
    path: &Path,
    is_right: impl Fn(&fs::Metadata) -> bool,
    read: impl FnOnce(&Path) -> Done<T>,
) -> Result<Found<T>, Refused> {
    let refused = |_: Error| Refused::of(path);
    let is_nothing = |error: &Error| error.kind() == ErrorKind::NotFound;
    let mut whole = folder.to_owned();
    let on_the_way: Vec<PathBuf> = path
        .parent()
        .into_iter()
        .flat_map(Path::iter)
        .map(PathBuf::from)
        .collect();
    for part in on_the_way {
        whole.push(part);
        match fs::symlink_metadata(&whole) {
            Ok(about) if about.is_dir() => {}
            Ok(_) => return Ok(Found::Unreadable),
            Err(error) if is_nothing(&error) => return Ok(Found::Nothing),
            Err(error) => return Err(refused(error)),
        }
    }
    let whole = folder.join(path);
    let found = fs::symlink_metadata(&whole).and_then(|about| {
        if is_right(&about) {
            read(&whole).map(Found::Whole)
        } else {
            Ok(Found::Unreadable)
        }
    });
    match found {
        Ok(found) => Ok(found),
        Err(error) if is_nothing(&error) => Ok(Found::Nothing),
        Err(error) => Err(refused(error)),
    }
}

/// What follows the line of an object, if the line is the hash of it (FMT-3.9).
pub(crate) fn proved(object: &[u8]) -> Option<&[u8]> {
    let (line, rest) = object.split_at_checked(65)?;
    let digits = std::str::from_utf8(line).ok()?.strip_suffix('\n')?;
    (Hash::of_digits(digits)? == Hash::of_bytes(rest)).then_some(rest)
}
