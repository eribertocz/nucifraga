//! The orders of `restore` (STO-4.10, STO-4.11): a backup takes the place of what there is, what there was comes back, or it
//! is no longer kept. At any moment there is the whole state of before or the whole one that comes in.

use std::io;
use std::path::PathBuf;

use nucifraga_contracts::{Hash, UtcInstant};
use nucifraga_ports::{StoreFailure, StoredPath};

use crate::change::is_ours;
use crate::cipher::InstallationKey;
use crate::copy::Copy;
use crate::deletion::remove_unfinished;
use crate::disk::Thing;
use crate::files::{Files, STORAGE, found};
use crate::half_done::{
    self, Complete, Way, bring_back, discard, discard_unfinished, has, is_kept,
};
use crate::layout::{
    COMPLETE, COPYING, FORMAT, HASH_OF_INDEX, INDEX, LOCK, OF_THE_SYSTEM, REPLACED, RESTORING,
};
use crate::lock::Lock;
use crate::refusal::{is_full, refused, unavailable};
use crate::verify::{self, Checked, VerifyFailure};
use crate::{Directory, OpenFailure, Outside, begin, keys};

/// What is restored, and where.
pub struct RestoreOrder<'a> {
    /// The folder of the backup.
    pub source: PathBuf,
    /// The key with which it was written.
    pub key: &'a InstallationKey,
    /// Where it goes.
    pub place: Place,
}

/// Where a backup is restored.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Place {
    /// In the place of the storage.
    Storage {
        /// Where it is.
        path: PathBuf,
        /// What is done if the state of before another restore is still kept.
        kept: Kept,
    },
    /// In another directory, which is empty or does not exist.
    Apart(PathBuf),
}

/// What a restore does if what there was before another one is still kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kept {
    /// It is refused.
    Prevents,
    /// It stays, and what there is now is deleted: whoever asks for it has a copy.
    Stays,
}

/// How a restore ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Restored {
    /// When the backup was begun.
    pub at: UtcInstant,
    /// What was already damaged when it was made.
    pub damaged: Vec<StoredPath>,
    /// Whether one that had been cut was ended first.
    pub is_resumed: Resumed,
    /// How many bytes the state of before has, if it is kept.
    pub kept: Option<u64>,
}

/// What there was before a restore is back.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Undone {
    /// The keys that were already damaged or did not open, with the path that they had while they were kept.
    pub closed: Vec<StoredPath>,
    /// Whether one that had been cut was ended first.
    pub is_resumed: Resumed,
}

/// Whether an order ended first a restore that had been cut.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resumed {
    /// There was none.
    Nothing,
    /// It did.
    Restore,
}

/// Why an order of `restore` did not do it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RestoreFailure {
    /// The backup does not serve.
    Backup(VerifyFailure),
    /// The place does not let itself be used, or the installation key does not open what would come in.
    Storage(OpenFailure),
    /// What there was before another restore is still kept.
    RestoredBefore,
    /// Nothing is kept from before a restore.
    NothingKept,
    /// The directory has something.
    NotEmpty,
    /// There is no room.
    Full,
}

impl From<VerifyFailure> for RestoreFailure {
    fn from(failure: VerifyFailure) -> Self {
        Self::Backup(failure)
    }
}

impl From<OpenFailure> for RestoreFailure {
    fn from(failure: OpenFailure) -> Self {
        Self::Storage(failure)
    }
}

impl From<StoreFailure> for RestoreFailure {
    fn from(failure: StoreFailure) -> Self {
        Self::Storage(failure.into())
    }
}

impl From<io::Error> for RestoreFailure {
    fn from(failure: io::Error) -> Self {
        if is_full(&failure) {
            Self::Full
        } else {
            unavailable(failure).into()
        }
    }
}

/// Puts a backup in its place. If it was cut, the same order ends it, and so does the next start.
///
/// # Errors
///
/// Those of `RestoreFailure`. Nothing was changed, or it was cut and goes on.
pub fn restore(order: &RestoreOrder<'_>, outside: Outside) -> Result<Restored, RestoreFailure> {
    let (path, is_apart) = match &order.place {
        Place::Storage { path, .. } => (path, false),
        Place::Apart(path) => (path, true),
    };
    let files = files(path.clone(), outside);
    let source = verify::of_backup(&order.source, files.disk.clone());
    let checked = verify::check(&source)?;
    let damaged = checked.damaged();
    opens(&source, order.key, &damaged)?;
    if is_apart {
        admits_apart(&files)?;
    }
    begin::make(&files)?;
    let _locks = locks(&files)?;
    if is_apart {
        admits_apart(&files)?;
    }
    let ended = half_done::end(&files)?;
    let hash = Hash::of_bytes(&checked.bytes[0]);
    let is_done = |ended: &Complete| ended.backup.as_ref() == Some(&hash);
    if !ended.as_ref().is_some_and(is_done) {
        let way = way(&files, &order.place)?;
        bring(&files, &source, &checked, way)?;
        half_done::end(&files)?;
    }
    Ok(Restored {
        at: checked.index.at,
        damaged,
        is_resumed: resumed(ended.as_ref()),
        kept: kept(&files)?,
    })
}

/// Puts back what there was before the last restore, and deletes what there is.
///
/// # Errors
///
/// Those of `RestoreFailure`. Nothing was changed, or it was cut and goes on.
pub fn undo(
    storage: PathBuf,
    key: &InstallationKey,
    outside: Outside,
) -> Result<Undone, RestoreFailure> {
    let files = files(storage, outside);
    let _locks = locks_of_storage(&files)?;
    let ended = half_done::end(&files)?;
    let is_resumed = resumed(ended.as_ref());
    if !is_kept(&files)? {
        return match ended {
            // The one that was cut was this one.
            Some(ended) if ended.way == Way::Undo => Ok(Undone {
                closed: Vec::new(),
                is_resumed,
            }),
            _ => Err(RestoreFailure::NothingKept),
        };
    }
    let replaced = files.elsewhere(files.at(REPLACED), FORMAT);
    let closed = serves(&replaced, key).map_err(in_replaced)?;
    discard_unfinished(&files)?;
    bring_back(&files)?;
    Ok(Undone {
        closed: closed.iter().map(path_in_replaced).collect(),
        is_resumed,
    })
}

/// Deletes what there was before the last restore: what there is now is right.
///
/// # Errors
///
/// Those of `RestoreFailure`. Nothing was deleted, or it is no longer kept and the next start deletes what is left.
pub fn keep(storage: PathBuf, outside: Outside) -> Result<Resumed, RestoreFailure> {
    let files = files(storage, outside);
    let _locks = locks_of_storage(&files)?;
    let ended = half_done::end(&files)?;
    if !is_kept(&files)? {
        return Err(RestoreFailure::NothingKept);
    }
    discard(&files, REPLACED)?;
    Ok(resumed(ended.as_ref()))
}

impl Directory {
    /// How many bytes the state of before a restore has, if it is kept.
    ///
    /// # Errors
    ///
    /// The disk refuses to say it.
    pub fn kept(&self) -> Result<Option<u64>, StoreFailure> {
        kept(&self.files).map_err(refused(REPLACED))
    }
}

fn files(storage: PathBuf, outside: Outside) -> Files {
    Files {
        storage,
        sign: LOCK,
        disk: outside.disk.into(),
        randomness: outside.randomness.into(),
    }
}

/// Nobody else uses the storage nor copies it.
fn locks(files: &Files) -> Result<[Lock; 2], OpenFailure> {
    Ok([Lock::take(files, LOCK)?, Lock::take(files, COPYING)?])
}

/// The same, of a storage that is there. In a folder that never was one not even the files of the locks are made.
fn locks_of_storage(files: &Files) -> Result<[Lock; 2], RestoreFailure> {
    let names = files.disk.names(&files.storage)?;
    let is_one = |name: &String| [LOCK, REPLACED, RESTORING].contains(&name.as_str());
    if !names.iter().any(is_one) {
        return Err(RestoreFailure::NothingKept);
    }
    Ok(locks(files)?)
}

fn resumed(ended: Option<&Complete>) -> Resumed {
    match ended {
        Some(_) => Resumed::Restore,
        None => Resumed::Nothing,
    }
}

/// Whether a directory has nothing, or only a restore of this kind that was cut (STO-4.11). It may be there or not.
fn admits_apart(files: &Files) -> Result<(), RestoreFailure> {
    let files = files.elsewhere(files.storage.clone(), STORAGE);
    let Some(names) = found(files.disk.names(&files.storage))? else {
        return Ok(());
    };
    let admits = if has(&files, &format!("{RESTORING}/{COMPLETE}"))? {
        half_done::read(&files)?.is_some_and(|complete| complete.way == Way::Apart)
    } else {
        let known = [LOCK, COPYING, RESTORING, OF_THE_SYSTEM];
        names.iter().all(|name| known.contains(&name.as_str()))
    };
    admits.then_some(()).ok_or(RestoreFailure::NotEmpty)
}

/// Which restore it is, once none is half done.
fn way(files: &Files, place: &Place) -> Result<Way, RestoreFailure> {
    match place {
        Place::Apart(_) if half_done::entries(files, STORAGE)?.is_empty() => Ok(Way::Apart),
        Place::Apart(_) => Err(RestoreFailure::NotEmpty),
        Place::Storage { kept, .. } => match (is_kept(files)?, kept) {
            (false, _) => Ok(Way::First),
            (true, Kept::Stays) => Ok(Way::Again),
            (true, Kept::Prevents) => Err(RestoreFailure::RestoredBefore),
        },
    }
}

/// Copies a backup beside what there is, and says that it is complete. After a failure nothing of it is left.
fn bring(files: &Files, source: &Files, checked: &Checked, way: Way) -> Result<(), RestoreFailure> {
    remove_unfinished(files).map_err(|refused| refused.told())?;
    discard_unfinished(files)?;
    files.disk.make_folder(&files.at(RESTORING))?;
    let brought = copy(files, source, checked).and_then(|()| {
        files.disk.flush_folder(&files.storage)?;
        let paths = checked.index.files.items().iter();
        let firsts = paths.map(|file| file.path.as_str().split('/').next().unwrap_or_default());
        let mut entries: Vec<String> = firsts.map(str::to_owned).collect();
        entries.dedup();
        let complete = Complete {
            way,
            backup: Some(Hash::of_bytes(&checked.bytes[0])),
            entries,
        };
        Ok(files.replace(RESTORING, COMPLETE, complete.written().as_bytes())?)
    });
    if brought.is_err() {
        // The reason goes first. If it was complete and this fails too, it was not a failure: the next start ends it.
        let complete = files.at(RESTORING).join(COMPLETE);
        let discarded = found(files.disk.remove(&complete)).and_then(|_| discard_unfinished(files));
        discarded.unwrap_or_default();
    }
    brought
}

/// Each file is compared again with the index, because it is another reading.
fn copy(files: &Files, source: &Files, checked: &Checked) -> Result<(), RestoreFailure> {
    let mut copy = Copy::new(files.elsewhere(files.at(RESTORING), STORAGE));
    for file in checked.index.files.items() {
        let path = file.path.as_str();
        let (folder, name) = path.rsplit_once('/').unwrap_or((STORAGE, path));
        let content = verify::read(source, folder, name)?;
        if Hash::of_bytes(&content) != file.sha256 {
            return Err(verify::damaged([path.to_owned()]).into());
        }
        copy.put(path.to_owned(), &content)?;
    }
    for (name, content) in [INDEX, HASH_OF_INDEX].into_iter().zip(&checked.bytes) {
        copy.put(name.to_owned(), content)?;
    }
    Ok(copy.flush()?)
}

/// Whether the installation key opens those of a backup, but the ones that were damaged.
fn opens(source: &Files, key: &InstallationKey, damaged: &[StoredPath]) -> Result<(), OpenFailure> {
    let closed = match begin::check_essential_keys(source, key) {
        // It is not solved as in a storage: another installation key is needed.
        Err(OpenFailure::OneKey(_)) => return Err(OpenFailure::Key),
        checked => checked.and_then(|()| Ok(keys::closed(source, key)?))?,
    };
    if closed.iter().all(|path| damaged.contains(path)) {
        Ok(())
    } else {
        Err(OpenFailure::Key)
    }
}

/// Whether what was kept has what nothing works without. It gives the other keys that are of no use.
fn serves(kept: &Files, key: &InstallationKey) -> Result<Vec<StoredPath>, OpenFailure> {
    is_ours(kept)?;
    begin::check_installation(kept)?;
    begin::check_essential_keys(kept, key)?;
    Ok(keys::closed(kept, key)?)
}

/// So nobody takes it for the path of the storage in use.
fn in_replaced(failure: OpenFailure) -> OpenFailure {
    match failure {
        OpenFailure::Damaged(path) => OpenFailure::Damaged(path_in_replaced(&path)),
        OpenFailure::OneKey(path) => OpenFailure::OneKey(path_in_replaced(&path)),
        failure => failure,
    }
}

fn path_in_replaced(path: &StoredPath) -> StoredPath {
    // Those of the keys and of the first level are short.
    StoredPath::ours(&format!("{REPLACED}/{}", path.as_str())).unwrap_or_else(|_| path.clone())
}

fn kept(files: &Files) -> io::Result<Option<u64>> {
    if !is_kept(files)? {
        return Ok(None);
    }
    let mut size: u64 = 0;
    let mut places = vec![files.at(REPLACED)];
    while let Some(place) = places.pop() {
        match files.disk.look(&place)? {
            Thing::Folder => {
                let names = files.disk.names(&place)?.into_iter();
                places.extend(names.map(|name| place.join(name)));
            }
            Thing::File { length, .. } => size = size.saturating_add(length),
            Thing::Strange => {}
        }
    }
    Ok(Some(size))
}
