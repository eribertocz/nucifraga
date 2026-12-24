//! How the installation key changes (FMT-5.4): every key that it wraps is wrapped again, and nothing else is written. Until
//! it ends, each of them opens with one of the two, and the same change goes on with it.

use std::io;
use std::path::{Path, PathBuf};

use nucifraga_contracts::Identifier;
use nucifraga_ports::{Randomness, StoreFailure, StoredPath};

use crate::begin::{self, Format, above, essential};
use crate::cipher::InstallationKey;
use crate::deletion::remove;
use crate::files::{Files, STORAGE, UNFINISHED};
use crate::keys::{self, StoredKey, Wrapped, Wrapper};
use crate::layout::{self, CHANGING, FORMAT, KEYS, KEYS_OF_NOBODY, KeyPath, damaged, place_of_key};
use crate::lock::Lock;
use crate::refusal::{is_full, refused};
use crate::{Disk, OpenFailure};

/// More than what `changing` has.
const BYTES_OF_CHANGING: usize = 1000;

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
    // Also before the lock, whose file is not made where there is no storage.
    is_ours(&files)?;
    let _lock = Lock::take(&files)?;
    is_ours(&files)?;
    let survey = Survey::of(&files, change)?;
    let mark = format!("{}\n", change.to.hash().as_str());
    survey.admits(&files, change.damage, &mark)?;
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

fn flush(disk: &dyn Disk, file: &Path) -> io::Result<()> {
    disk.flush_file(file)?;
    above(file).map_or(Ok(()), |folder| disk.flush_folder(&folder))
}

/// What there is before writing.
#[derive(Default)]
struct Survey {
    /// The folders of the keys of each owner.
    folders: Vec<String>,
    /// Those of the first level that open with the key of before.
    to_wrap: Vec<(KeyPath, Wrapped)>,
    damaged: Vec<StoredPath>,
    /// Those of the first level that open only with the new key.
    changed: usize,
    /// Those that open with neither.
    closed: usize,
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
        for name in essential(&names) {
            let path = format!("{KEYS_OF_NOBODY}/{name}");
            let is_damaged = survey.damaged.iter().any(|one| one.as_str() == path);
            if is_damaged || !names.contains(&name) {
                return Err(damaged(&path).into());
            }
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
            self.changed = self.changed.saturating_add(1);
        } else {
            self.closed = self.closed.saturating_add(1);
        }
    }

    /// Whether the change may begin or go on. `mark` is what `changing` holds during it.
    fn admits(&self, files: &Files, damage: Damage, mark: &str) -> Result<(), ChangeFailure> {
        if damage == Damage::Stops && !self.damaged.is_empty() {
            return Err(ChangeFailure::Damaged(self.damaged.clone()));
        }
        let changing = files.read(STORAGE, CHANGING, BYTES_OF_CHANGING);
        let is_of_another = match changing.map_err(refused(CHANGING))? {
            None if self.closed > 0 => return Err(OpenFailure::Key.into()),
            None => false,
            Some(earlier) => earlier != mark.as_bytes(),
        };
        // That another change was begun is of no matter while everything still opens with the key of before.
        if is_of_another && self.changed.saturating_add(self.closed) > 0 {
            Err(ChangeFailure::AnotherChange)
        } else if self.closed > 0 {
            Err(OpenFailure::KeyHalfChanged.into())
        } else {
            Ok(())
        }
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
