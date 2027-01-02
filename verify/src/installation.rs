//! The two files that say what a folder is: `format` and `installation` (FMT-3.1, FMT-3.6, FMT-3.9).

use std::path::Path;

use crate::disk::{self, Found, Refused};
use crate::schema::is_uuid;

/// The greatest layout that this program reads.
const LAYOUT: u64 = 2;

/// Why nothing more of the folders is looked at.
pub(crate) enum Stop {
    /// This file is damaged or missing.
    Damaged(&'static str),
    /// The outside place is of another installation than the storage. With the path of its file.
    Another(&'static str),
    /// A newer version wrote the storage.
    Newer,
    /// The disk did not let this be read, so nothing can be said of the record.
    Refused(String),
}

impl From<Refused> for Stop {
    fn from(Refused(path): Refused) -> Self {
        Self::Refused(path)
    }
}

/// Looks whether this program reads the layout of a storage or of a backup.
pub(crate) fn check_format(storage: &Path) -> Result<(), Stop> {
    let number = disk::file(storage, Path::new("format"))?.and_then(|bytes| {
        let text = String::from_utf8(bytes).ok()?;
        let digits = text.strip_prefix("nucifraga ")?.strip_suffix('\n')?;
        let written = digits.bytes().all(|one| one.is_ascii_digit()) && !digits.starts_with('0');
        // A number that does not fit is newer than any.
        (written && !digits.is_empty()).then(|| digits.parse().unwrap_or(u64::MAX))
    });
    match number {
        Found::Whole(number) if number <= LAYOUT => Ok(()),
        Found::Whole(_) => Err(Stop::Newer),
        Found::Nothing | Found::Unreadable => Err(Stop::Damaged("format")),
    }
}

/// The identifier that the file `installation` of a folder has.
pub(crate) fn read(folder: &Path) -> Result<Found<String>, Refused> {
    let found = disk::file(folder, Path::new("installation"))?;
    Ok(found.and_then(|bytes| {
        let text = std::str::from_utf8(disk::proved(&bytes)?).ok()?;
        let identifier = text.strip_suffix('\n')?;
        is_uuid(identifier).then(|| identifier.to_owned())
    }))
}
