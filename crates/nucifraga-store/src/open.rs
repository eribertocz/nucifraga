//! How the storage is opened (STO-1.4, STO-4.13).

use std::path::PathBuf;
use std::sync::Mutex;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::{Identifier, Word};
use nucifraga_ports::{Clock, Randomness, StoreFailure, StreamName};

use crate::begin::{self, Format};
use crate::cipher::InstallationKey;
use crate::deletion::{is_gone, remove, remove_unfinished};
use crate::directory::State;
use crate::files::{Files, STORAGE, UNFINISHED};
use crate::half_done;
use crate::keyring::Keys;
use crate::layout::{self, COPYING, KEYS, LOCK, REPLACED, RESTORING};
use crate::lock::Lock;
use crate::reading;
use crate::refusal::{Refused, at, refused};
use crate::room::{Need, Reserve, ReserveSize};
use crate::streams::{Pending, Streams};
use crate::{Directory, Disk, OpenFailure};

/// Which directory, and as whom it is written.
pub struct Settings {
    /// Where it is.
    pub path: PathBuf,
    /// Who writes.
    pub replica: Identifier,
    /// The key of the installation, which opens the others.
    pub key: InstallationKey,
    /// What is kept for the last acts of a full disk.
    pub reserve: ReserveSize,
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

/// A storage that is open.
pub struct Opened {
    /// The storage.
    pub directory: Directory,
    /// What stays closed, each one with its path: whether it is damaged, or the disk refuses it, which may pass. All the
    /// rest works.
    pub closed: Vec<StoreFailure>,
}

/// A storage that belongs to this process, still without opening: what there is in it has not been looked at.
pub struct Taken {
    files: Files,
    lock: Lock,
    format: Format,
    clock: Box<dyn Clock>,
    replica: Identifier,
    key: InstallationKey,
    reserve: ReserveSize,
}

impl Taken {
    /// Makes the folder if there is none, and takes its lock (STO-1.9).
    ///
    /// # Errors
    ///
    /// Another process has it, a later version wrote it, or the disk refuses it.
    pub fn take(settings: Settings, outside: Outside) -> Result<Self, OpenFailure> {
        let files = Files {
            storage: settings.path,
            sign: LOCK,
            disk: outside.disk.into(),
            randomness: outside.randomness.into(),
        };
        begin::make(&files)?;
        // Also before the lock, whose file is not made where a later version writes. A restore that was cut may have
        // left there the one of before.
        if !half_done::is_cut(&files)? {
            begin::format(&files)?;
        }
        let lock = Lock::take(&files, LOCK)?;
        if half_done::is_cut(&files)? {
            let _alone = Lock::take(&files, COPYING)?;
            half_done::end(&files)?;
        }
        let format = begin::format(&files)?;
        Ok(Self {
            files,
            lock,
            format,
            clock: outside.clock,
            replica: settings.replica,
            key: settings.key,
            reserve: settings.reserve,
        })
    }

    /// Whether nothing was ever kept in it.
    pub fn is_new(&self) -> bool {
        self.format == Format::Missing
    }

    /// Opens it, and begins it if it is new. What an earlier process left half done is ended or deleted.
    ///
    /// # Errors
    ///
    /// Those of `OpenFailure`.
    pub fn open(self) -> Result<Opened, OpenFailure> {
        let Self {
            files,
            lock,
            format,
            clock,
            replica,
            key,
            reserve,
        } = self;
        if format == Format::Ours {
            begin::check_installation(&files)?;
            begin::check_keys(&files, &key)?;
        }
        let mut closed = Vec::new();
        end_the_first_level(&files, &mut closed)?;
        let now = clock.now();
        let mut reserve = Reserve::new(reserve);
        let try_links = || files.try_links().map_err(at(STORAGE));
        let tried = reserve.write(&files, &now, Need::Upkeep, try_links);
        tried.map_err(|refused| without_links(&refused))?;
        if format == Format::Missing {
            begin::begin(&files, &key, &now)?;
        }
        for refused in reserve.complete(&files, &now) {
            tell(Err(refused), &mut closed)?;
        }
        let directory = Directory {
            files,
            clock,
            replica,
            key,
            state: Mutex::new(State {
                reserve,
                streams: Streams::default(),
                keys: Keys::default(),
            }),
            lock,
            was_lost: false.into(),
        };
        directory.end_what_was_cut(&mut closed)?;
        // If it was the whole disk that refused, it is not of each thing.
        directory.files.is_there()?;
        Ok(Opened { directory, closed })
    }
}

impl Directory {
    /// Takes a storage and opens it.
    ///
    /// # Errors
    ///
    /// Those of `OpenFailure`.
    pub fn open(settings: Settings, outside: Outside) -> Result<Opened, OpenFailure> {
        Taken::take(settings, outside)?.open()
    }

    /// Looks at each folder of keys and of blobs and at each stream, and ends what was half done in it.
    fn end_what_was_cut(&self, closed: &mut Vec<StoreFailure>) -> Result<(), StoreFailure> {
        let mut state = self.state();
        let owners = self.files.names(KEYS).map_err(refused(KEYS))?;
        for owner in owners {
            tell(self.tidy(&mut state, &format!("{KEYS}/{owner}")), closed)?;
        }
        for stream in streams(&self.files, layout::BLOBS, closed)? {
            tell(self.tidy(&mut state, &layout::blobs(&stream)), closed)?;
        }
        for stream in streams(&self.files, layout::STREAMS, closed)? {
            let folder = layout::stream(&stream);
            let tidied = self.tidy(&mut state, &folder);
            if tidied.is_err() {
                state.streams.leave_pending(&stream, Pending::Tidying);
            }
            let ended = tidied.and_then(|()| {
                let is_gone = is_gone(&self.files, &stream);
                if is_gone.map_err(refused(&folder))? {
                    self.end_deletion(&mut state, &stream)
                } else {
                    Ok(())
                }
            });
            tell(ended, closed)?;
        }
        Ok(())
    }

    /// Deletes the files of a folder that were never whole, and the folder if nothing is left: a deletion that was cut at
    /// its end leaves it so.
    pub(crate) fn tidy(&self, state: &mut State, folder: &str) -> Result<(), StoreFailure> {
        let tidy = || {
            remove(&self.files, folder, |name| name.starts_with(UNFINISHED))?;
            if self.files.names(folder).map_err(at(folder))?.is_empty() {
                self.files.remove_folder(folder).map_err(at(folder))?;
            }
            Ok(())
        };
        let now = self.clock.now();
        let tidied = state.reserve.write(&self.files, &now, Need::Upkeep, tidy);
        tidied.map_err(|refused| refused.told())
    }
}

/// Deletes what an earlier process left half done in the first level. What does not go is told.
fn end_the_first_level(files: &Files, closed: &mut Vec<StoreFailure>) -> Result<(), OpenFailure> {
    let unfinished = remove_unfinished(files);
    tell(unfinished.map_err(|refused| refused.told()), closed)?;
    let replaced = remove(files, REPLACED, |name| name.starts_with(UNFINISHED));
    tell(replaced.map_err(|refused| refused.told()), closed)?;
    // A `complete` that came back would delete what is written from now on. Anything else that is left there is only told.
    half_done::settle_unfinished(files).map_err(|_| OpenFailure::Restoring)?;
    let restoring = half_done::discard_unfinished(files);
    tell(restoring.map_err(refused(RESTORING)), closed)?;
    Ok(())
}

/// Why what is written there has not its name.
fn without_links(refused: &Refused) -> OpenFailure {
    if refused.is_unsupported() {
        OpenFailure::KindOfDisk
    } else {
        OpenFailure::Unavailable
    }
}

/// What is damaged or refused closes only itself: it is told, and the start goes on.
fn tell(
    ended: Result<(), StoreFailure>,
    closed: &mut Vec<StoreFailure>,
) -> Result<(), StoreFailure> {
    match ended {
        Err(told @ (StoreFailure::Damaged(_) | StoreFailure::Refused(_))) => {
            closed.push(told);
            Ok(())
        }
        ended => ended,
    }
}

/// The streams that have a folder in `streams` or in `blobs`.
fn streams(
    files: &Files,
    what: &str,
    closed: &mut Vec<StoreFailure>,
) -> Result<Vec<StreamName>, StoreFailure> {
    let mut streams = Vec::new();
    for kind in StreamKind::ALL {
        let listed = reading::streams(files, what, *kind);
        tell(listed.map(|listed| streams.extend(listed)), closed)?;
    }
    Ok(streams)
}
