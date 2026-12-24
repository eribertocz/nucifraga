//! The first files of the storage, and what says that it is one (STO-1.4, FMT-3.6, FMT-3.9).

use std::io::{self, ErrorKind};
use std::path::Path;

use nucifraga_ports::StoreFailure;
use uuid::Builder;

use crate::OpenFailure;
use crate::files::{Files, STORAGE, UNFINISHED, found};
use crate::layout::{FORMAT, INSTALLATION, LOCK, RESERVE, damaged};
use crate::refusal::is_strange;
use crate::summed::{content, summed};

/// The version of the layout that this program writes and reads.
const LAYOUT: u64 = 1;

/// What the first level may hold before the storage begins, besides what was never whole.
const BEFORE_THE_BEGINNING: [&str; 5] = [LOCK, RESERVE, INSTALLATION, "copying", "lost+found"];

/// More than what `format` and `installation` have.
const BYTES_OF_A_FIRST_FILE: usize = 1000;

/// Whether the storage has already begun.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Format {
    Missing,
    Ours,
}

/// Makes the folder of the storage if the one above exists and can be flushed.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn make(files: &Files) -> io::Result<()> {
    let above = match files.storage.parent() {
        Some(above) if above == Path::new("") => Path::new("."),
        Some(above) => above,
        None => return Ok(()),
    };
    let exists = found(files.disk.look(&files.storage))?.is_some();
    match files.disk.flush_folder(above) {
        // Whoever may not flush it made nothing there: it is tried before.
        Err(refused) if exists && refused.kind() == ErrorKind::PermissionDenied => {}
        flushed => flushed?,
    }
    if exists {
        // It may be a link, and what it leads to has to be a folder.
        return files.disk.names(&files.storage).map(drop);
    }
    match files.disk.make_folder(&files.storage) {
        // Another one that starts at the same time made it, and the lock says who goes on.
        Err(made) if made.kind() == ErrorKind::AlreadyExists => {}
        made => made?,
    }
    files.disk.flush_folder(above)
}

/// Without one of the first files nothing is of use, so a disk that does not give it is not damage of the file.
fn first_level(path: &str) -> impl Fn(io::Error) -> StoreFailure {
    move |failure| {
        if is_strange(&failure) {
            damaged(path)
        } else {
            StoreFailure::Unavailable
        }
    }
}

/// Reads the version of the layout.
///
/// # Errors
///
/// It is not one that this program reads.
pub(crate) fn format(files: &Files) -> Result<Format, OpenFailure> {
    let read = files.read(STORAGE, FORMAT, BYTES_OF_A_FIRST_FILE);
    let Some(content) = read.map_err(first_level(FORMAT))? else {
        return Ok(Format::Missing);
    };
    let version = std::str::from_utf8(&content).ok().and_then(version);
    match version {
        Some(LAYOUT) => Ok(Format::Ours),
        Some(newer) if newer > LAYOUT => Err(OpenFailure::Newer),
        _ => Err(damaged(FORMAT).into()),
    }
}

/// The number of `nucifraga <n>` and a line feed, written in its only way.
fn version(content: &str) -> Option<u64> {
    let version = content.strip_prefix("nucifraga ")?.strip_suffix('\n')?;
    let number: u64 = version.parse().ok()?;
    (number.to_string() == version).then_some(number)
}

/// Looks at whether the storage that began still has its identifier.
///
/// # Errors
///
/// It is not there, or its line does not match.
pub(crate) fn check_installation(files: &Files) -> Result<(), OpenFailure> {
    let read = files.read(STORAGE, INSTALLATION, BYTES_OF_A_FIRST_FILE);
    let read = read.map_err(first_level(INSTALLATION))?;
    if read.is_some_and(|object| content(&object).is_some()) {
        Ok(())
    } else {
        Err(damaged(INSTALLATION).into())
    }
}

/// Writes the first files. `format` is the last one, so without it nothing was ever confirmed here, and it begins again.
///
/// # Errors
///
/// There is something of somebody else, or the disk refuses it.
pub(crate) fn begin(files: &Files) -> Result<(), OpenFailure> {
    let names = files.names(STORAGE)?;
    let is_known = |name: &String| {
        name.starts_with(UNFINISHED) || BEFORE_THE_BEGINNING.contains(&name.as_str())
    };
    if !names.iter().all(is_known) {
        return Err(damaged(FORMAT).into());
    }
    found(files.disk.remove(&files.at(INSTALLATION)))?;
    let mut random = [0; 16];
    let filled = files.randomness.fill(&mut random);
    filled.map_err(|_| OpenFailure::Unavailable)?;
    let installation = Builder::from_random_bytes(random).into_uuid();
    let installation = summed(format!("{installation}\n").as_bytes());
    files.place(STORAGE, INSTALLATION, &installation)?;
    let format = format!("nucifraga {LAYOUT}\n");
    files.place(STORAGE, FORMAT, format.as_bytes())?;
    Ok(())
}
