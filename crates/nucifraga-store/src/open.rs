//! How the storage is opened (STO-1.4, STO-4.13).

use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::Mutex;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::{Identifier, UtcInstant, Word};
use nucifraga_ports::{Clock, Randomness, StoreFailure, StreamName};

use crate::begin::{self, Format};
use crate::cipher::InstallationKey;
use crate::deletion::{is_gone, remove, remove_until, remove_whole};
use crate::directory::State;
use crate::files::{Files, STORAGE, UNFINISHED};
use crate::half_done;
use crate::keyring::Keys;
use crate::layout::{self, BLOBS, COPYING, GONE, KEYS, LOCK, REPLACED, RESTORING, STREAMS};
use crate::lock::{Lock, Unlocked};
use crate::reading;
use crate::refusal::{Refused, at, refused, unavailable};
use crate::room::{Need, Reserve, ReserveSize};
use crate::shown_path::shown_name;
use crate::streams::Streams;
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
    /// What stays closed of what was looked at, each one with its path: whether it is damaged, or the disk refuses it,
    /// which may pass. All the rest works.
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
            end_restore(&files)?;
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

    /// Opens it, and begins it if it is new. What an earlier process left half done is ended or deleted, but for what is in
    /// the streams, which `Directory::end_half_done` ends.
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
        let mut unfinished = set_unfinished_aside(&files, &mut closed)?;
        let now = clock.now();
        let mut reserve = Reserve::new(reserve);
        let mut written = first_writes(&files, &key, format, &now, &mut reserve);
        if written.as_ref().is_err_and(is_refused) && !unfinished.is_empty() {
            // There may be no room but for what was set aside.
            delete_unfinished(&files, &mut unfinished, &mut closed)?;
            // Now it is on disk whether the first try gave its name to the last file.
            let format = begin::format(&files)?;
            written = first_writes(&files, &key, format, &now, &mut reserve);
        }
        written?;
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
                unfinished,
                streams: Streams::default(),
                keys: Keys::default(),
            }),
            lock,
            was_lost: false.into(),
        };
        directory.end_in_keys(&mut closed)?;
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

    /// Ends what was left half done in the folders of keys, without which nobody would know which keys there are.
    fn end_in_keys(&self, closed: &mut Vec<StoreFailure>) -> Result<(), StoreFailure> {
        let mut state = self.state();
        for owner in self.files.names(KEYS).map_err(refused(KEYS))? {
            tell(self.tidy(&mut state, &format!("{KEYS}/{owner}")), closed)?;
        }
        Ok(())
    }

    /// Deletes what the start set aside, and ends what an earlier process left half done in each stream and in its blobs,
    /// while others read and write (STO-4.13). It may take long, so it is for once the storage is ready. It tells what
    /// stays closed, and what is told as `Unavailable` is of the whole storage: then it goes no further, nor when whoever
    /// called is ending.
    pub fn end_half_done(&self, is_ending: &dyn Fn() -> bool, tell: &mut dyn FnMut(StoreFailure)) {
        // What is in the place of a storage that was moved is not ours, and whoever asks for this one is told (STO-1.9).
        let is_ending = &|| is_ending() || self.is_lost();
        // If it is the whole disk that refuses, it is not of each thing. It gives whether there is more to look at.
        let mut goes_on = |failure| {
            if self.is_lost() {
                return false;
            }
            let is_there = self.files.is_there().is_ok() && failure != StoreFailure::Unavailable;
            tell(if is_there {
                failure
            } else {
                StoreFailure::Unavailable
            });
            is_there
        };
        if !self.end_in_the_first_level(is_ending, &mut goes_on) {
            return;
        }
        for what in [BLOBS, STREAMS] {
            for kind in StreamKind::ALL {
                let streams = match reading::streams(&self.files, what, *kind) {
                    Ok(streams) => streams,
                    Err(failure) if goes_on(failure.clone()) => continue,
                    Err(_) => return,
                };
                for stream in streams {
                    if is_ending() {
                        return;
                    }
                    let ended = self.end_in(what, &stream);
                    if ended.is_err_and(|failure| !goes_on(failure)) {
                        return;
                    }
                }
            }
        }
    }

    /// Deletes what the start set aside. It gives whether there is more to look at.
    fn end_in_the_first_level(
        &self,
        is_ending: &dyn Fn() -> bool,
        goes_on: &mut dyn FnMut(StoreFailure) -> bool,
    ) -> bool {
        let unfinished = std::mem::take(&mut self.state().unfinished);
        if unfinished.is_empty() {
            return true;
        }
        for name in unfinished {
            let place = self.files.storage.join(&name);
            match remove_until(is_ending, &*self.files.disk, &place) {
                Ok(()) => {}
                Err(failure) if failure.kind() == ErrorKind::Interrupted => return false,
                Err(failure) => {
                    if !goes_on(refused(&shown_name(&name))(failure)) {
                        return false;
                    }
                }
            }
        }
        // Some systems give back the room only then.
        let flushed = self.files.disk.flush_folder(&self.files.storage);
        flushed.map_or_else(|failure| goes_on(unavailable(failure)), |()| true)
    }

    /// Nobody waits for the lock while there is nothing to end.
    fn end_in(&self, what: &str, stream: &StreamName) -> Result<(), StoreFailure> {
        let is_of_blobs = what == BLOBS;
        let folder = if is_of_blobs {
            layout::blobs(stream)
        } else {
            layout::stream(stream)
        };
        let is_half_done = |name: &String| name.starts_with(UNFINISHED) || name == GONE;
        let names = self.files.names(&folder);
        if names.is_ok_and(|names| !names.is_empty() && !names.iter().any(is_half_done)) {
            return Ok(());
        }
        // From here on nobody else writes there, and it is looked at again.
        let mut state = self.state();
        if self.is_lost() {
            return Err(StoreFailure::Unavailable);
        }
        let tidied = self.tidy(&mut state, &folder);
        if is_of_blobs {
            return tidied;
        }
        if tidied.is_err() {
            state.streams.leave_pending(stream).tidying = true;
        }
        tidied?;
        if is_gone(&self.files, stream).map_err(refused(&folder))? {
            self.end_deletion(&mut state, stream)?;
        }
        Ok(())
    }

    /// Deletes the files of a folder that were never whole, and the folder if nothing is left: a deletion that was cut at
    /// its end leaves it so.
    pub(crate) fn tidy(&self, state: &mut State, folder: &str) -> Result<(), StoreFailure> {
        let tidy = || {
            self.remove(folder, |name| name.starts_with(UNFINISHED))?;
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

/// Ends a restore that was cut (STO-4.11). What is left of what it brought is for `set_unfinished_aside`.
fn end_restore(files: &Files) -> Result<(), OpenFailure> {
    let _alone = Lock::take(files, COPYING).map_err(|unlocked| match unlocked {
        Unlocked::Refused(refused) => OpenFailure::RestoreCut(refused.path()),
        held => held.into(),
    })?;
    half_done::end(files)?;
    Ok(())
}

/// Makes certain that nobody takes for good what an earlier process left half done in the first level, and gives its names,
/// for `Directory::end_half_done`: deleting it may take long. What does not let it be done is told.
fn set_unfinished_aside(
    files: &Files,
    closed: &mut Vec<StoreFailure>,
) -> Result<Vec<OsString>, OpenFailure> {
    let replaced = remove(files, REPLACED, |name| name.starts_with(UNFINISHED));
    tell(replaced.map_err(|refused| refused.told()), closed)?;
    // A `complete` that came back would delete what is written from now on. Anything else that is left there is only told.
    if half_done::settle_there(files, RESTORING).map_err(|_| OpenFailure::restoring(RESTORING))? {
        let unfinished = files.unfinished_name().map_err(unavailable)?;
        let restoring = half_done::set_aside(files, RESTORING, &unfinished);
        let restoring = restoring.or_else(|refused| {
            if refused.is_full() {
                // Not even for another name. It goes from where it is.
                return half_done::discard_unfinished(files);
            }
            Err(refused)
        });
        // Also if it was the first level that refused: what is told is what is left there.
        let restoring = restoring.map_err(io::Error::from);
        tell(restoring.map_err(refused(RESTORING)), closed)?;
    }
    let mut unfinished = files.true_names(STORAGE).map_err(unavailable)?;
    unfinished.retain(|name| shown_name(name).starts_with(UNFINISHED));
    Ok(unfinished)
}

/// What the start writes before the rest: without it, it does not go on.
fn first_writes(
    files: &Files,
    key: &InstallationKey,
    format: Format,
    now: &UtcInstant,
    reserve: &mut Reserve,
) -> Result<(), OpenFailure> {
    let try_links = || files.try_links().map_err(at(STORAGE));
    let tried = reserve.write(files, now, Need::Upkeep, try_links);
    tried.map_err(|refused| without_links(&refused))?;
    match format {
        Format::Missing => begin::begin(files, key, now),
        Format::Ours => Ok(()),
    }
}

/// Deletes now what was set aside. What does not go is told.
fn delete_unfinished(
    files: &Files,
    unfinished: &mut Vec<OsString>,
    closed: &mut Vec<StoreFailure>,
) -> Result<(), StoreFailure> {
    for name in unfinished.drain(..) {
        let removed = remove_whole(&*files.disk, &files.storage.join(&name));
        tell(removed.map_err(refused(&shown_name(&name))), closed)?;
    }
    // Some systems give back the room only then.
    let flushed = files.disk.flush_folder(&files.storage);
    flushed.map_err(unavailable)
}

/// Whether it may be done once the disk no longer refuses something.
fn is_refused(failure: &OpenFailure) -> bool {
    matches!(failure, OpenFailure::Unavailable | OpenFailure::Refused(_))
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
