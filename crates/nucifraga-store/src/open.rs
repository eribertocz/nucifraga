//! How the storage begins, the first time and the others (STO-1.4, FMT-3.6).

use std::collections::BTreeMap;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::{Code, Identifier, Word};
use nucifraga_ports::{Clock, Randomness, StoreFailure, StoredPath, StreamName};
use uuid::Builder;

use crate::directory::{State, unavailable};
use crate::files::{Files, STORAGE, UNFINISHED, found};
use crate::layout::{self, FORMAT, INSTALLATION, LOCK, RESERVE, damaged};
use crate::lock::Lock;
use crate::room::Reserve;
use crate::summed::summed;
use crate::{Directory, Disk};

/// The version of the layout that this program writes and reads.
const LAYOUT: u64 = 1;

/// What the first level may hold before the storage begins, besides what was half done.
const BEFORE_THE_BEGINNING: [&str; 5] = [LOCK, RESERVE, INSTALLATION, "copying", "lost+found"];

/// Which directory, and as whom it is written.
pub struct Settings {
    /// Where it is.
    pub path: PathBuf,
    /// Who writes.
    pub replica: Identifier,
    /// How many bytes are kept for the last acts of a full disk.
    pub reserve: usize,
}

/// What it asks of the outside.
pub struct Outside {
    /// The disk where the directory is.
    pub disk: Box<dyn Disk>,
    /// When each event is written.
    pub clock: Box<dyn Clock>,
    /// For the identifier of the installation and the names of what is not whole yet.
    pub randomness: Box<dyn Randomness>,
}

/// Why the storage does not open.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OpenFailure {
    /// Another process has it.
    Locked,
    /// A later version wrote it, and nothing of it was touched.
    Newer,
    /// This is damaged, or should be there and is not.
    Damaged(StoredPath),
    /// The folder cannot be made, read or written, or its file system does not give two names to a file.
    Unavailable,
}

impl OpenFailure {
    /// The code with which it is told.
    pub fn code(&self) -> Code {
        match self {
            Self::Locked => Code::StoLocked,
            Self::Newer => Code::DelStateNewer,
            Self::Damaged(_) => Code::StoDamaged,
            Self::Unavailable => Code::StoUnavailable,
        }
    }
}

impl From<StoreFailure> for OpenFailure {
    fn from(failure: StoreFailure) -> Self {
        match failure {
            StoreFailure::Damaged(path) => Self::Damaged(path),
            StoreFailure::Unavailable | StoreFailure::TooLarge => Self::Unavailable,
        }
    }
}

impl From<io::Error> for OpenFailure {
    fn from(failure: io::Error) -> Self {
        unavailable(failure).into()
    }
}

/// Whether the storage has already begun.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Format {
    Missing,
    Ours,
}

impl Directory {
    /// Opens the storage, and begins it if there is none. What an earlier process left half done is ended or deleted.
    ///
    /// # Errors
    ///
    /// Those of `OpenFailure`.
    pub fn open(settings: Settings, outside: Outside) -> Result<Self, OpenFailure> {
        let files = Files {
            storage: settings.path,
            disk: outside.disk,
            randomness: outside.randomness,
        };
        make(&files)?;
        // Also before the lock, whose file is not made where a later version writes.
        format(&files)?;
        let lock = Lock::take(&files.at(LOCK))?;
        files.try_links()?;
        delete_unfinished(&files, STORAGE)?;
        if format(&files)? == Format::Missing {
            begin(&files)?;
        }
        files.disk.flush_folder(&files.storage)?;
        let state = State {
            reserve: Reserve::open(&files, settings.reserve)?,
            ends: BTreeMap::new(),
        };
        let directory = Self {
            files,
            clock: outside.clock,
            replica: settings.replica,
            state: Mutex::new(state),
            _lock: lock,
        };
        directory.end_what_was_cut()?;
        Ok(directory)
    }

    /// Deletes the files that were never whole, and goes on with the deletions that were cut.
    fn end_what_was_cut(&self) -> Result<(), OpenFailure> {
        for stream in streams(&self.files, layout::BLOBS)? {
            delete_unfinished(&self.files, &layout::blobs(&stream))?;
        }
        for stream in streams(&self.files, layout::STREAMS)? {
            delete_unfinished(&self.files, &layout::stream(&stream))?;
            self.end_deletion(&self.state(), &stream)?;
        }
        Ok(())
    }
}

/// Makes the folder of the storage if the one above exists.
fn make(files: &Files) -> io::Result<()> {
    let made = files.disk.make_folder(&files.storage);
    let existed = match made {
        Err(made) if made.kind() == ErrorKind::AlreadyExists => true,
        made => made.map(|()| false)?,
    };
    let above = match files.storage.parent() {
        Some(above) if above == Path::new("") => Path::new("."),
        Some(above) => above,
        None => return Ok(()),
    };
    match files.disk.flush_folder(above) {
        // Whoever may not write there did not make it now, nor in an earlier start that was cut.
        Err(refused) if existed && refused.kind() == ErrorKind::PermissionDenied => Ok(()),
        flushed => flushed,
    }
}

/// Reads the version of the layout.
fn format(files: &Files) -> Result<Format, OpenFailure> {
    let Some(content) = found(files.disk.read(&files.at(FORMAT)))? else {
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

/// Writes the first files. `format` is the last one, so without it nothing was ever confirmed here, and it begins again.
fn begin(files: &Files) -> Result<(), OpenFailure> {
    let names = files.names(STORAGE)?;
    if names
        .iter()
        .any(|name| !BEFORE_THE_BEGINNING.contains(&name.as_str()))
    {
        return Err(damaged(FORMAT).into());
    }
    if names.iter().any(|name| name == INSTALLATION) {
        files.disk.remove(&files.at(INSTALLATION))?;
    }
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

fn delete_unfinished(files: &Files, folder: &str) -> io::Result<()> {
    let names = files.names(folder)?;
    let mut unfinished = names.iter().filter(|name| name.starts_with(UNFINISHED));
    unfinished.try_for_each(|name| files.disk.remove(&files.at(&format!("{folder}/{name}"))))
}

/// The streams that have a folder in `streams` or in `blobs`.
fn streams(files: &Files, what: &str) -> io::Result<Vec<StreamName>> {
    let mut streams = Vec::new();
    for kind in StreamKind::ALL {
        let names = files.names(&format!("{what}/{}", kind.word()))?;
        let ids = names
            .into_iter()
            .filter_map(|id| Identifier::as_it_came(id).ok());
        streams.extend(ids.map(|id| StreamName { kind: *kind, id }));
    }
    Ok(streams)
}
