//! The first files of the storage, and what says that it is one (STO-1.4, FMT-3.6, FMT-3.9).

use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use nucifraga_contracts::{Text, UtcInstant, form};
use nucifraga_ports::{StoreFailure, StoredPath};
use uuid::Builder;

use crate::OpenFailure;
use crate::cipher::{InstallationKey, Key};
use crate::deletion::remove;
use crate::files::{Files, STORAGE, UNFINISHED, found};
use crate::keys::{self, DataKey, StoredKey, Wrapped, Wrapper, second_of};
use crate::layout::{
    self, CHANGING, COPYING, FORMAT, INSTALLATION, KEYS, KEYS_OF_NOBODY, KeyPath, LOCK, NAMES,
    OF_THE_SYSTEM, RESERVE, RESTORING, Series, damaged,
};
use crate::refusal::{is_strange, refused};
use crate::summed::{content, summed};

/// The version of the layout that this program writes and reads.
const LAYOUT: u64 = 1;

/// What the first level may hold before the storage begins, besides what was never whole.
const BEFORE_THE_BEGINNING: [&str; 6] = [LOCK, RESERVE, INSTALLATION, KEYS, COPYING, OF_THE_SYSTEM];

/// More than what `format` and `installation` have.
const BYTES_OF_A_FIRST_FILE: usize = 1000;

/// What names an installation, as the index of a backup writes it.
pub(crate) type InstallationId = Text<form::Uuid, 0, 200>;

/// Whether the storage has already begun.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Format {
    Missing,
    Ours,
}

/// The folder where something is. The root of a disk has none.
pub(crate) fn above(path: &Path) -> Option<PathBuf> {
    let above = path.parent()?;
    let is_here = above == Path::new("");
    Some(if is_here { Path::new(".") } else { above }.to_owned())
}

/// Makes the folder of the storage if the one above exists and can be flushed.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn make(files: &Files) -> io::Result<()> {
    let Some(above) = above(&files.storage) else {
        return Ok(());
    };
    let above = &above;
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
    match version(&content) {
        Some(LAYOUT) => Ok(Format::Ours),
        Some(newer) if newer > LAYOUT => Err(OpenFailure::Newer),
        _ => Err(damaged(FORMAT).into()),
    }
}

/// Whether the layout of something is of a later version. It is written as in `format`, without its line feed.
pub(crate) fn is_newer(layout: &str) -> bool {
    version(format!("{layout}\n").as_bytes()).is_some_and(|version| version > LAYOUT)
}

/// Whether `format` says the version of this program.
pub(crate) fn is_ours(format: &[u8]) -> bool {
    version(format) == Some(LAYOUT)
}

/// The number of `nucifraga <n>` and a line feed, written in its only way.
fn version(content: &[u8]) -> Option<u64> {
    let content = std::str::from_utf8(content).ok()?;
    let version = content.strip_prefix("nucifraga ")?.strip_suffix('\n')?;
    let number: u64 = version.parse().ok()?;
    (number.to_string() == version).then_some(number)
}

/// The identifier that `installation` holds. Nothing, if it is damaged.
pub(crate) fn identifier(object: &[u8]) -> Option<InstallationId> {
    let line = std::str::from_utf8(content(object)?).ok()?;
    InstallationId::as_it_came(line.strip_suffix('\n')?.to_owned()).ok()
}

/// Looks at whether the storage that began still has its identifier.
///
/// # Errors
///
/// It is not there, or its line does not match.
pub(crate) fn check_installation(files: &Files) -> Result<(), OpenFailure> {
    let read = files.read(STORAGE, INSTALLATION, BYTES_OF_A_FIRST_FILE);
    let read = read.map_err(first_level(INSTALLATION))?;
    if read.is_some_and(|object| identifier(&object).is_some()) {
        Ok(())
    } else {
        Err(damaged(INSTALLATION).into())
    }
}

/// Looks at whether the installation key opens those without which nothing starts (FMT-5.4). It touches nothing.
///
/// # Errors
///
/// It does not, one is damaged, or a change of key was left half done.
pub(crate) fn check_keys(files: &Files, key: &InstallationKey) -> Result<(), OpenFailure> {
    let changing = files.read(STORAGE, CHANGING, BYTES_OF_A_FIRST_FILE);
    if changing.map_err(first_level(CHANGING))?.is_some() {
        return Err(OpenFailure::KeyHalfChanged);
    }
    check_essential_keys(files, key)?;
    let names = files
        .names(KEYS_OF_NOBODY)
        .map_err(refused(KEYS_OF_NOBODY))?;
    let secrets = names.iter().filter(|name| name.starts_with("secrets-"));
    for path in secrets.filter_map(|name| layout::key(KEYS_OF_NOBODY, name)) {
        let wrapped = first_level_key(files, &path)?;
        wrapped.open(&path, &key.0).ok_or(OpenFailure::Key)?;
    }
    Ok(())
}

/// The same, only of `names` and of the key in use of the company.
///
/// # Errors
///
/// One is damaged, or does not open. If both are, `names` goes first: then it is not the right installation key.
pub(crate) fn check_essential_keys(
    files: &Files,
    key: &InstallationKey,
) -> Result<(), OpenFailure> {
    let names = files
        .names(KEYS_OF_NOBODY)
        .map_err(refused(KEYS_OF_NOBODY))?;
    let path = |name: &String| layout::key(KEYS_OF_NOBODY, name).ok_or(OpenFailure::Unavailable);
    let [names, company] = &essential(&names);
    let [names, company] = [path(names)?, path(company)?];
    let opens = |path| Ok::<_, OpenFailure>(first_level_key(files, path)?.open(path, &key.0));
    opens(&names)?.ok_or(OpenFailure::Key)?;
    opens(&company)?.ok_or_else(|| one_key(&company))?;
    Ok(())
}

/// That only this key, without which nothing works, does not open.
pub(crate) fn one_key(path: &KeyPath) -> OpenFailure {
    StoredPath::ours(path.as_str()).map_or(OpenFailure::Key, OpenFailure::OneKey)
}

/// A key without which nothing works, as it is stored.
///
/// # Errors
///
/// It is damaged, and so it is if it is missing or destroyed, or if the installation key is not what wraps it.
pub(crate) fn first_level_key(files: &Files, path: &KeyPath) -> Result<Wrapped, OpenFailure> {
    match keys::read(files, path)? {
        Some(StoredKey::Wrapped(wrapped)) if wrapped.by == Wrapper::Installation => Ok(wrapped),
        _ => Err(damaged(path.as_str()).into()),
    }
}

/// Of the names of the keys of nobody, those without which nothing works. That of the company has no number if there is
/// none, because nobody knows it.
pub(crate) fn essential(names: &[String]) -> [String; 2] {
    let company = Series::Company;
    let last = company.last(names);
    let last = last.map_or_else(|| company.word().to_owned(), |last| company.name(last));
    [NAMES.to_owned(), last]
}

/// Writes the first files. `format` is the last one, so without it nothing was ever confirmed here, and it begins again.
///
/// # Errors
///
/// There is something of somebody else, or the disk refuses it.
pub(crate) fn begin(
    files: &Files,
    key: &InstallationKey,
    now: &UtcInstant,
) -> Result<(), OpenFailure> {
    let names = files.names(STORAGE)?;
    let is_known = |name: &String| {
        name.starts_with(UNFINISHED)
            || name == RESTORING
            || BEFORE_THE_BEGINNING.contains(&name.as_str())
    };
    let owners = files.names(KEYS)?;
    let has_owners = owners.iter().any(|owner| owner != "_");
    if has_owners || !names.iter().all(is_known) {
        return Err(damaged(FORMAT).into());
    }
    if names.iter().any(|name| name == RESTORING) {
        // It would have another name by now if the disk had let it.
        return Err(OpenFailure::restoring(RESTORING));
    }
    found(files.disk.remove(&files.at(INSTALLATION)))?;
    let mut random = [0; 16];
    let filled = files.randomness.fill(&mut random);
    filled.map_err(|_| OpenFailure::Unavailable)?;
    let installation = Builder::from_random_bytes(random).into_uuid();
    let installation = summed(format!("{installation}\n").as_bytes());
    files.place(STORAGE, INSTALLATION, &installation)?;
    begin_keys(files, key, now)?;
    let format = format!("nucifraga {LAYOUT}\n");
    files.place(STORAGE, FORMAT, format.as_bytes())?;
    Ok(())
}

/// The keys that every storage has, new.
fn begin_keys(files: &Files, key: &InstallationKey, now: &UtcInstant) -> Result<(), OpenFailure> {
    let removed = remove(files, KEYS_OF_NOBODY, |_| true);
    removed.map_err(|refused| refused.told())?;
    files.settle(KEYS_OF_NOBODY)?;
    for name in [NAMES.to_owned(), Series::Company.name(second_of(now))] {
        let path = layout::key(KEYS_OF_NOBODY, &name).ok_or(OpenFailure::Unavailable)?;
        let new = Key::new(&*files.randomness).map_err(|_| OpenFailure::Unavailable)?;
        let new = DataKey { path, key: new };
        let by = (Wrapper::Installation, &key.0);
        let wrapped = Wrapped::new(&*files.randomness, &new, by, now.clone())?;
        files.place(KEYS_OF_NOBODY, &name, &wrapped.object())?;
    }
    Ok(())
}
