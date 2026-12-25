//! Whether a backup is complete and nobody altered it (STO-4.2). It only reads.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use nucifraga_contracts::types::backup_1::{Backup, BackupFile};
use nucifraga_contracts::{Hash, Json, Shape, UtcInstant};
use nucifraga_ports::{StoreFailure, StoredPath};

use crate::begin::{self, InstallationId};
use crate::disk::Thing;
use crate::files::{Files, STORAGE, UNFINISHED};
use crate::layout::{FORMAT, HASH_OF_INDEX, INDEX, INSTALLATION, OF_THE_SYSTEM};
use crate::objects::{self, Held, Look, Object};
use crate::refusal::is_strange;
use crate::summed::line;
use crate::{Disk, OpenFailure, SystemRandomness};

/// How many damaged things are told by their name (STO-4.2).
const TOLD: usize = 990;

/// The longest path that a report admits.
const LONGEST_PATH: usize = 300;

/// A backup that serves.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Verified {
    /// When it was begun.
    pub at: UtcInstant,
    /// What was already damaged when it was made.
    pub damaged: Vec<StoredPath>,
}

/// Why a backup does not serve.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum VerifyFailure {
    /// It is no folder that can be read.
    NoFolder,
    /// A later version made it.
    Newer,
    /// The disk does not give something of it, which may pass.
    Unavailable,
    /// These are missing, are not what they were, or were not there.
    Damaged {
        /// The first ones.
        first: Vec<StoredPath>,
        /// How many more there are.
        more: usize,
    },
}

impl From<StoreFailure> for VerifyFailure {
    fn from(_: StoreFailure) -> Self {
        Self::Unavailable
    }
}

/// Checks each hash, number and chain of a backup.
///
/// # Errors
///
/// Those of `VerifyFailure`.
pub fn verify(source: &Path, disk: Box<dyn Disk>) -> Result<Verified, VerifyFailure> {
    let checked = check(&of_backup(source, disk.into()))?;
    Ok(Verified {
        damaged: checked.damaged(),
        at: checked.index.at,
    })
}

/// The files of a backup.
pub(crate) fn of_backup(source: &Path, disk: Arc<dyn Disk>) -> Files {
    Files {
        storage: source.to_owned(),
        sign: INDEX,
        disk,
        // Nothing is written there.
        randomness: Arc::new(SystemRandomness),
    }
}

/// What was read of a backup that is right.
pub(crate) struct Checked {
    pub(crate) index: Backup,
    /// The bytes of `backup.json` and of `backup.sha256`.
    pub(crate) bytes: [Vec<u8>; 2],
}

impl Checked {
    /// What was already damaged when it was made.
    pub(crate) fn damaged(&self) -> Vec<StoredPath> {
        let damaged = self.index.damaged.items().iter();
        let damaged = damaged.filter_map(|path| StoredPath::ours(path.as_str()).ok());
        damaged.collect()
    }
}

/// The same as `verify`, with all that it read of its index.
///
/// # Errors
///
/// Those of `verify`.
pub(crate) fn check(files: &Files) -> Result<Checked, VerifyFailure> {
    let names = files.disk.names(&files.storage);
    let names = names.map_err(|_| VerifyFailure::NoFolder)?;
    if !names.iter().any(|name| name == INDEX) {
        return Err(damaged([INDEX.to_owned()]));
    }
    if begin::format(files) == Err(OpenFailure::Newer) {
        return Err(VerifyFailure::Newer);
    }
    let bytes = [
        read(files, STORAGE, INDEX)?,
        read(files, STORAGE, HASH_OF_INDEX)?,
    ];
    let [of_index, hash] = &bytes;
    if line(of_index).as_bytes() != hash {
        // One of the two is wrong, and nobody knows which.
        return Err(damaged([INDEX, HASH_OF_INDEX].map(str::to_owned)));
    }
    let index = index(of_index)?;
    let mut wrong = Comparison::of(&index).whole(files)?;
    wrong.extend(strange(files, &index)?);
    if wrong.is_empty() {
        Ok(Checked { index, bytes })
    } else {
        Err(damaged(wrong))
    }
}

/// What a file of a backup holds, by its folder and its name.
pub(crate) fn read(files: &Files, folder: &str, name: &str) -> Result<Vec<u8>, VerifyFailure> {
    let path = || match folder {
        STORAGE => name.to_owned(),
        folder => format!("{folder}/{name}"),
    };
    match files.read(folder, name, usize::MAX) {
        Ok(Some(content)) => Ok(content),
        Ok(None) => Err(damaged([path()])),
        Err(failure) if is_strange(&failure) => Err(damaged([path()])),
        Err(_) => Err(VerifyFailure::Unavailable),
    }
}

fn index(bytes: &[u8]) -> Result<Backup, VerifyFailure> {
    let wrong = || damaged([INDEX.to_owned()]);
    let json = Json::read(bytes).map_err(|_| wrong())?;
    // Before the rest, which a later version may write in another way.
    if let Json::Object(members) = &json
        && let Some(Json::Text(layout)) = members.get("layout")
        && begin::is_newer(layout)
    {
        return Err(VerifyFailure::Newer);
    }
    let index = Backup::from_json(json).map_err(|_| wrong())?;
    let is_in_order = |[one, next]: &[BackupFile; 2]| one.path < next.path;
    if index.to_json().canonical() != bytes || !index.files.items().array_windows().all(is_in_order)
    {
        return Err(wrong());
    }
    Ok(index)
}

/// Tells the first ones by their name.
pub(crate) fn damaged(paths: impl IntoIterator<Item = String>) -> VerifyFailure {
    let mut paths = paths.into_iter();
    let first = paths.by_ref().take(TOLD).filter_map(|path| told(&path));
    let first = first.collect();
    let more = paths.count();
    VerifyFailure::Damaged { first, more }
}

/// A path that a report admits. One that somebody else put there may have any name.
fn told(path: &str) -> Option<StoredPath> {
    let shown = |one: char| match one {
        one if one.is_control() => format!("U+{:04X}", u32::from(one)),
        one => one.to_string(),
    };
    let shown: String = path.chars().map(shown).collect::<String>();
    StoredPath::as_it_came(shown.chars().take(LONGEST_PATH).collect()).ok()
}

/// What the index says, against what there is.
struct Comparison<'a> {
    files: BTreeMap<&'a str, &'a BackupFile>,
    /// What may be wrong, because it already was.
    was_damaged: BTreeSet<&'a str>,
    installation: &'a InstallationId,
    wrong: BTreeSet<String>,
}

impl<'a> Comparison<'a> {
    fn of(index: &'a Backup) -> Self {
        let files = index.files.items().iter();
        let files: BTreeMap<_, _> = files.map(|file| (file.path.as_str(), file)).collect();
        let damaged = index.damaged.items().iter();
        let first = [FORMAT, INSTALLATION].into_iter();
        Self {
            wrong: first
                .filter(|name| !files.contains_key(name))
                .map(str::to_owned)
                .collect(),
            files,
            was_damaged: damaged.map(|path| path.as_str()).collect(),
            installation: &index.installation,
        }
    }

    /// The paths of all that is wrong.
    fn whole(mut self, files: &Files) -> Result<BTreeSet<String>, VerifyFailure> {
        let streams = objects::streams(files)?;
        let mut look = Look::new(files, None);
        look.first_level(&mut |object| self.see(object))?;
        for stream in &streams {
            look.stream(stream, &mut |object| self.see(object))?;
            look.blobs(stream, &mut |object| self.see(object))?;
        }
        look.keys(&mut |object| self.see(object))?;
        // What is left is not there, or is nothing that a backup has.
        let left = self.files.into_keys().map(str::to_owned);
        self.wrong.extend(left);
        Ok(self.wrong)
    }

    fn see(&mut self, object: Object) -> Result<(), VerifyFailure> {
        let Object { path, held, .. } = object;
        let listed = self.files.remove(path.as_str());
        let (is_whole, content) = match &held {
            Held::Whole(content) => (true, Some(content)),
            Held::Damaged(content) => (false, Some(content)),
            Held::Strange | Held::Missing => (false, None),
            Held::Refused => return Err(VerifyFailure::Unavailable),
        };
        let is_as_listed = listed.is_none_or(|listed| {
            content.is_some_and(|content| {
                Hash::of_bytes(content) == listed.sha256
                    && i64::try_from(content.len()) == Ok(listed.size.get())
            })
        });
        let is_other = path == INSTALLATION
            && content
                .and_then(|content| begin::identifier(content))
                .as_ref()
                != Some(self.installation);
        let was_damaged = self.was_damaged.contains(path.as_str());
        if !is_as_listed || is_other || !(is_whole || was_damaged) {
            self.wrong.insert(path);
        }
        Ok(())
    }
}

/// The files that the index does not name. A folder without files is nothing.
fn strange(files: &Files, index: &Backup) -> Result<Vec<String>, VerifyFailure> {
    let known = index.files.items();
    let is_known = |path: &str| {
        let place = known.binary_search_by(|file| file.path.as_str().cmp(path));
        place.is_ok() || [INDEX, HASH_OF_INDEX].contains(&path)
    };
    let mut strange = Vec::new();
    let mut folders = vec![String::new()];
    while let Some(folder) = folders.pop() {
        let names = files.disk.names(&files.at(&folder));
        let names = names.map_err(|_| VerifyFailure::Unavailable)?;
        for name in names {
            let is_ignored =
                name.starts_with(UNFINISHED) || (folder == STORAGE && name == OF_THE_SYSTEM);
            if is_ignored {
                continue;
            }
            let path = if folder == STORAGE {
                name
            } else {
                format!("{folder}/{name}")
            };
            if is_known(&path) {
                continue;
            }
            let thing = files.disk.look(&files.at(&path));
            match thing.map_err(|_| VerifyFailure::Unavailable)? {
                Thing::Folder => folders.push(path),
                Thing::File { .. } | Thing::Strange => strange.push(path),
            }
        }
    }
    Ok(strange)
}
