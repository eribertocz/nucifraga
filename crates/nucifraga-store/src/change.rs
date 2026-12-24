//! How the installation key changes (FMT-5.4): every key that it wraps is wrapped again, and nothing else is written. Until
//! it ends, each of them opens with one of the two, and the same change goes on with it.

use std::io;
use std::path::{Path, PathBuf};

use nucifraga_contracts::Identifier;
use nucifraga_ports::{Randomness, StoreFailure, StoredPath};

use crate::begin::{self, Format, above, essential, first_level_key};
use crate::cipher::InstallationKey;
use crate::deletion::remove;
use crate::files::{Files, STORAGE, UNFINISHED};
use crate::keys::{self, StoredKey, Wrapped, Wrapper};
use crate::layout::{self, CHANGING, FORMAT, KEYS, KEYS_OF_NOBODY, KeyPath, damaged, place_of_key};
use crate::lock::Lock;
use crate::refusal::{is_full, refused};
use crate::summed::first_line;
use crate::{Disk, OpenFailure};

/// More than what `changing` has.
const BYTES_OF_CHANGING: usize = 1000;

/// As many as Linux follows.
const MOST_LINKS: usize = 40;

/// What is changed.
pub struct KeyChange<'a> {
    /// Where the storage is.
    pub storage: PathBuf,
    /// The key with which it was written.
    pub from: &'a InstallationKey,
    /// The one with which it will open.
    pub to: &'a InstallationKey,
    /// Where the new one is kept.
    pub file: &'a Path,
    /// What is done if a key is damaged.
    pub damage: Damage,
}

/// What is done with the keys that are damaged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Damage {
    /// Nothing is changed.
    Stops,
    /// They stay as they are, and the others change. Those without which nothing works stop it all the same.
    Stays,
}

/// Why the key was not changed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ChangeFailure {
    /// The storage does not open. Nothing was written.
    Storage(OpenFailure),
    /// These keys are damaged. Nothing was written.
    Damaged(Vec<StoredPath>),
    /// Another change was left half done, with another new key. Nothing was written.
    AnotherChange,
    /// The file of the new key cannot be left on disk. Nothing was written.
    File,
    /// There is no room. The same change goes on when there is.
    Full,
}

impl From<OpenFailure> for ChangeFailure {
    fn from(failure: OpenFailure) -> Self {
        Self::Storage(failure)
    }
}

impl From<StoreFailure> for ChangeFailure {
    fn from(failure: StoreFailure) -> Self {
        Self::Storage(failure.into())
    }
}

/// Changes the installation key of a storage that nobody uses. If it was cut, the same change ends it.
///
/// # Errors
///
/// Those of `ChangeFailure`. After one while it writes, the change is half done, and the same one goes on.
pub fn change_key(
    change: &KeyChange<'_>,
    disk: Box<dyn Disk>,
    randomness: Box<dyn Randomness>,
) -> Result<(), ChangeFailure> {
    let files = Files {
        storage: change.storage.clone(),
        disk,
        randomness,
    };
    // A folder that is not there is not one that is of something else.
    files
        .disk
        .names(&files.storage)
        .map_err(OpenFailure::from)?;
    // Also before the lock, whose file is not made where there is no storage.
    is_ours(&files)?;
    let _lock = Lock::take(&files)?;
    is_ours(&files)?;
    let survey = Survey::of(&files, change)?;
    let mark = mark(change);
    survey.admits(&files, change, &mark)?;
    flush(&*files.disk, change.file).map_err(|_| ChangeFailure::File)?;
    for folder in &survey.folders {
        // What was never whole may be another name of a key of before.
        let removed = remove(&files, folder, |name| name.starts_with(UNFINISHED));
        removed.map_err(|refused| refused.told())?;
    }
    write(&files, change, &survey, &mark).map_err(|failure| {
        if is_full(&failure) {
            ChangeFailure::Full
        } else {
            ChangeFailure::Storage(failure.into())
        }
    })
}

fn is_ours(files: &Files) -> Result<(), OpenFailure> {
    match begin::format(files)? {
        Format::Ours => Ok(()),
        Format::Missing => Err(damaged(FORMAT).into()),
    }
}

/// What `changing` holds: a line with the hash of the new key, and another one with that of the old one.
fn mark(change: &KeyChange<'_>) -> String {
    let [to, from] = [change.to, change.from].map(InstallationKey::hash);
    format!("{}\n{}\n", to.as_str(), from.as_str())
}

/// The line that names the new key.
fn new_key(changing: &[u8]) -> Option<&[u8]> {
    first_line(changing).map(|(line, _)| line)
}

/// The file of the new key and its folder, and those of each link that leads to it.
fn flush(disk: &dyn Disk, file: &Path) -> io::Result<()> {
    let mut file = file.to_owned();
    for _ in 0..MOST_LINKS {
        let folder = above(&file).ok_or(io::ErrorKind::IsADirectory)?;
        disk.flush_folder(&folder)?;
        match disk.target(&file)? {
            Some(target) => file = folder.join(target),
            None => return disk.flush_file(&file),
        }
    }
    Err(io::ErrorKind::InvalidInput.into())
}

/// What there is before writing.
#[derive(Default)]
struct Survey {
    /// The folders of the keys of each owner.
    folders: Vec<String>,
    /// Those of the first level that open with the key of before.
    to_wrap: Vec<(KeyPath, Wrapped)>,
    damaged: Vec<StoredPath>,
    /// Whether one of the first level opens only with the new key.
    has_changed: bool,
    /// Those of the first level that open with neither key.
    closed: Vec<KeyPath>,
    /// Whether one of those is needed for everything.
    is_closed_whole: bool,
}

impl Survey {
    /// Looks at every key, and opens those of the first level.
    fn of(files: &Files, change: &KeyChange<'_>) -> Result<Self, OpenFailure> {
        let mut survey = Self::default();
        let owners = files.names(KEYS).map_err(refused(KEYS))?;
        for owner in owners
            .into_iter()
            .filter_map(|name| Identifier::as_it_came(name).ok())
        {
            let folder = layout::keys(&owner);
            let names = files.names(&folder).map_err(refused(&folder));
            let Some(names) = survey.sound(names)? else {
                continue;
            };
            for name in names {
                let Some(path) = layout::key(&folder, &name) else {
                    continue;
                };
                if let Some(Some(StoredKey::Wrapped(key))) =
                    survey.sound(keys::read(files, &path))?
                {
                    survey.add(change, path, key);
                }
            }
            survey.folders.push(folder);
        }
        let names = files
            .names(KEYS_OF_NOBODY)
            .map_err(refused(KEYS_OF_NOBODY))?;
        for path in essential(&names)
            .iter()
            .filter_map(|name| layout::key(KEYS_OF_NOBODY, name))
        {
            first_level_key(files, &path)?;
            survey.is_closed_whole |= survey.closed.contains(&path);
        }
        Ok(survey)
    }

    /// What was read, unless it is damaged, which is noted.
    fn sound<T>(&mut self, read: Result<T, StoreFailure>) -> Result<Option<T>, StoreFailure> {
        match read {
            Ok(read) => Ok(Some(read)),
            Err(StoreFailure::Damaged(path)) => {
                self.damaged.push(path);
                Ok(None)
            }
            Err(refused) => Err(refused),
        }
    }

    fn add(&mut self, change: &KeyChange<'_>, path: KeyPath, key: Wrapped) {
        if key.by != Wrapper::Installation {
            return;
        }
        let opens = |with: &InstallationKey| key.open(&path, &with.0).is_some();
        if opens(change.from) {
            self.to_wrap.push((path, key));
        } else if opens(change.to) {
            self.has_changed = true;
        } else {
            self.closed.push(path);
        }
    }

    /// Whether the change may begin or go on. `mark` is what `changing` holds during it.
    fn admits(
        &self,
        files: &Files,
        change: &KeyChange<'_>,
        mark: &str,
    ) -> Result<(), ChangeFailure> {
        let changing = match files.read(STORAGE, CHANGING, BYTES_OF_CHANGING) {
            // It is of no change.
            Err(long) if long.kind() == io::ErrorKind::FileTooLarge => Some(Vec::new()),
            read => read.map_err(refused(CHANGING))?,
        };
        // A change is not undone by its contrary: first it ends.
        let from = change.from.hash();
        let new = changing.as_deref().and_then(new_key);
        if self.has_changed && new == Some(from.as_str().as_bytes()) {
            return Err(ChangeFailure::AnotherChange);
        }
        // Whatever else it holds, a change whose keys open with one of the two can end.
        if !self.closed.is_empty() {
            match changing {
                None if self.is_closed_whole => return Err(OpenFailure::Key.into()),
                None => {}
                Some(changing) if new_key(&changing) != new_key(mark.as_bytes()) => {
                    return Err(ChangeFailure::AnotherChange);
                }
                // With another old key, all that is still to be changed would be left closed.
                Some(changing)
                    if changing != mark.as_bytes()
                        || self.is_closed_whole
                        || change.damage == Damage::Stops =>
                {
                    return Err(OpenFailure::KeyHalfChanged.into());
                }
                Some(_) => {}
            }
        }
        let closed = self.closed.iter();
        let closed = closed.filter_map(|path| StoredPath::ours(path.as_str()).ok());
        let damaged: Vec<StoredPath> = self.damaged.iter().cloned().chain(closed).collect();
        if change.damage == Damage::Stops && !damaged.is_empty() {
            return Err(ChangeFailure::Damaged(damaged));
        }
        Ok(())
    }
}

/// `changing` is on disk before the first key and until after the last one.
fn write(files: &Files, change: &KeyChange<'_>, survey: &Survey, mark: &str) -> io::Result<()> {
    files.replace(STORAGE, CHANGING, mark.as_bytes())?;
    for (path, stored) in &survey.to_wrap {
        let key = stored.open(path, &change.from.0);
        let key = key.ok_or(io::ErrorKind::InvalidData)?;
        let by = (Wrapper::Installation, &change.to.0);
        let wrapped = Wrapped::new(&*files.randomness, &key, by, stored.born.clone());
        let wrapped = wrapped.map_err(|_| io::Error::other("the key is not wrapped"))?;
        let (folder, name) = place_of_key(path);
        files.replace(folder, name, &wrapped.object())?;
    }
    for folder in &survey.folders {
        // Also those that a change that was cut had already changed.
        files.disk.flush_folder(&files.at(folder))?;
    }
    files.disk.remove(&files.at(CHANGING))?;
    files.disk.flush_folder(&files.storage)
}
