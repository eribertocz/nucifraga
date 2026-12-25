//! A disk that keeps after a cut only what the system promised: the content of a file that was flushed, and the names of a
//! folder that was flushed. The rest may be there or not, so a cut leaves several disks.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use super::invented::Scratch;
use crate::{Created, Disk, SystemDisk, Thing as Looked};

/// Who keeps one of its copies sees what the storage does with the others.
#[derive(Clone)]
pub(super) struct ForgetfulDisk(Arc<Mutex<State>>);

struct State {
    fault: Fault,
    /// How many bytes its files may have together.
    space: usize,
    /// How many files and folders it may have.
    places: usize,
    /// What a full disk says.
    full: ErrorKind,
    /// How many bytes were read.
    read: usize,
    /// What the system shows, by its path.
    seen: Names,
    /// The names that each folder had when it was flushed.
    flushed: BTreeMap<PathBuf, Names>,
    files: Vec<File>,
}

type Names = BTreeMap<PathBuf, Thing>;

/// What goes wrong. The calls that change something are counted, and `BlindOnce` counts the others.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Fault {
    None,
    /// The power is cut after so many calls.
    Cut(usize),
    /// After so many calls one is refused, and the others are not.
    Once(usize, ErrorKind),
    /// After so many calls of any kind one is refused, and the others are not.
    AnyOnce(usize),
    /// After so many looks at the disk one is refused, and the others are not.
    BlindOnce(usize),
    /// No file has two names.
    NoLinks,
    /// Nobody may read, write nor flush what has this name.
    Denied(&'static str),
    /// The part of the disk that has what has this name fails.
    Unreadable(&'static str),
    /// It is read, and nobody writes in it.
    ReadOnly,
    /// It says that it has no room only when a file is flushed, and this is all that it has.
    FullAtFlush(usize),
    /// A later version writes its number when the lock is looked at.
    NewerAtLock,
    /// Somebody else takes this name just before it is given to a file.
    TakenAtLink(&'static str),
    /// Somebody else makes `audit.key` when a folder that was already there is made.
    KeyAtFolder,
}

#[derive(Clone, Copy)]
enum Thing {
    Folder,
    /// By its place in the list of files: two names may be of the same one.
    File(usize),
}

struct File {
    content: Vec<u8>,
    flushed: bool,
}

/// What a cut leaves of what was not flushed.
#[derive(Clone, Copy, Debug)]
pub(super) enum Left {
    Nothing,
    /// The names, and only half of what the files held.
    Names,
    Everything,
    /// Of each name and of each content, one or the other. Another number chooses in another way.
    Some(u64),
}

impl Left {
    pub(super) const ALL: [Self; 5] = [
        Self::Nothing,
        Self::Names,
        Self::Everything,
        Self::Some(1),
        Self::Some(2),
    ];

    fn takes_name(self, path: &Path) -> bool {
        match self {
            Self::Nothing => false,
            Self::Names | Self::Everything => true,
            Self::Some(choice) => chance(choice, path).is_multiple_of(2),
        }
    }

    fn takes_content(self, path: &Path) -> bool {
        match self {
            Self::Nothing | Self::Names => false,
            Self::Everything => true,
            Self::Some(choice) => chance(choice, path) % 4 < 2,
        }
    }
}

/// The same in every run, although the folders of test have other names.
fn chance(choice: u64, path: &Path) -> u64 {
    let mut hasher = DefaultHasher::new();
    let name = path
        .file_name()
        .filter(|name| !name.to_string_lossy().starts_with(".tmp-"));
    (choice, name).hash(&mut hasher);
    hasher.finish()
}

impl ForgetfulDisk {
    /// A disk with what a folder holds, all of it flushed.
    pub(super) fn over(storage: &Path, fault: Fault) -> Self {
        let mut state = State {
            fault,
            space: usize::MAX,
            places: usize::MAX,
            full: ErrorKind::StorageFull,
            read: 0,
            seen: Names::new(),
            flushed: BTreeMap::new(),
            files: Vec::new(),
        };
        state.learn(storage);
        Self(Arc::new(Mutex::new(state)))
    }

    pub(super) fn put(&self, fault: Fault) {
        self.state().fault = fault;
    }

    /// From now on it has only this space left.
    pub(super) fn leave_space(&self, bytes: usize) {
        let mut state = self.state();
        state.space = state.used().saturating_add(bytes);
    }

    /// From now on it has room only for so many files and folders more.
    pub(super) fn leave_places(&self, places: usize) {
        let mut state = self.state();
        state.places = state.places_used().saturating_add(places);
    }

    /// From now on, this is what it says when it is full.
    pub(super) fn say_when_full(&self, full: ErrorKind) {
        self.state().full = full;
    }

    /// How many bytes were read of it.
    pub(super) fn bytes_read(&self) -> usize {
        self.state().read
    }

    /// Whether what had to go wrong did.
    pub(super) fn failed(&self) -> bool {
        matches!(self.state().fault, Fault::Cut(0) | Fault::None)
    }

    /// What there is in the folder of the storage after a cut now.
    pub(super) fn after_a_cut(&self, storage: &Path, left: Left) -> Scratch {
        let scratch = Scratch::new();
        self.state().leave(storage, scratch.path(), left);
        scratch
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap()
    }

    /// Counts a call that changes something, and refuses it if it is its turn.
    fn change(&self, path: &Path) -> io::Result<MutexGuard<'_, State>> {
        let mut state = self.state();
        state.is_let(path)?;
        state.fault = match state.fault {
            Fault::ReadOnly => return Err(ErrorKind::ReadOnlyFilesystem.into()),
            Fault::Cut(0) => return Err(io::Error::other("the power was cut")),
            Fault::Once(0, reason) => {
                state.fault = Fault::None;
                return Err(reason.into());
            }
            Fault::AnyOnce(0) => {
                state.fault = Fault::None;
                return Err(io::Error::other("the disk refuses"));
            }
            Fault::AnyOnce(calls) => Fault::AnyOnce(calls.saturating_sub(1)),
            Fault::Cut(calls) => Fault::Cut(calls.saturating_sub(1)),
            Fault::Once(calls, reason) => Fault::Once(calls.saturating_sub(1), reason),
            fault => fault,
        };
        Ok(state)
    }

    /// The same, of one that only reads.
    fn see(&self, path: &Path) -> io::Result<MutexGuard<'_, State>> {
        let mut state = self.state();
        state.is_let(path)?;
        state.fault = match state.fault {
            Fault::Cut(0) => return Err(io::Error::other("the power was cut")),
            Fault::BlindOnce(0) => {
                state.fault = Fault::None;
                return Err(io::Error::other("the disk is not read"));
            }
            Fault::AnyOnce(0) => {
                state.fault = Fault::None;
                return Err(io::Error::other("the disk refuses"));
            }
            Fault::AnyOnce(calls) => Fault::AnyOnce(calls.saturating_sub(1)),
            Fault::BlindOnce(looks) => Fault::BlindOnce(looks.saturating_sub(1)),
            fault => fault,
        };
        Ok(state)
    }
}

impl State {
    fn learn(&mut self, folder: &Path) {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                self.learn(&path);
                self.seen.insert(path, Thing::Folder);
            } else {
                let content = fs::read(&path).unwrap();
                self.add(&path, content, true);
            }
        }
        self.flush(folder);
    }

    fn add(&mut self, path: &Path, content: Vec<u8>, flushed: bool) {
        let file = Thing::File(self.files.len());
        self.files.push(File { content, flushed });
        self.seen.insert(path.to_owned(), file);
    }

    fn flush(&mut self, folder: &Path) {
        let names = inside(&self.seen, folder);
        let names = names.map(|(path, thing)| (path.clone(), *thing)).collect();
        self.flushed.insert(folder.to_owned(), names);
    }

    fn is_let(&self, path: &Path) -> io::Result<()> {
        match self.fault {
            Fault::Denied(name) if path.ends_with(name) => Err(ErrorKind::PermissionDenied.into()),
            Fault::Unreadable(name) if path.ends_with(name) => {
                Err(io::Error::other("this part of the disk fails"))
            }
            _ => Ok(()),
        }
    }

    /// The names of all that takes a place, and the files, each one once.
    fn places_used(&self) -> usize {
        let folders = self.seen.values().filter(|thing| thing.file().is_none());
        folders.count().saturating_add(self.files_used().len())
    }

    /// What a file takes comes back only when the disk no longer has its name.
    fn files_used(&self) -> BTreeSet<usize> {
        let flushed = self.flushed.values().flat_map(Names::values);
        let things = self.seen.values().chain(flushed);
        things.filter_map(Thing::file).collect()
    }

    fn has_place(&self) -> io::Result<()> {
        if self.places_used() < self.places {
            Ok(())
        } else {
            Err(self.full.into())
        }
    }

    fn used(&self) -> usize {
        let files = self.files_used().into_iter();
        files.map(|file| self.files[file].content.len()).sum()
    }

    /// Copies what is left of a folder. A name that is there now and was not when it was flushed, or the contrary, may be
    /// left or not.
    fn leave(&self, folder: &Path, copy: &Path, left: Left) {
        let nothing = Names::new();
        let flushed = self.flushed.get(folder).unwrap_or(&nothing);
        let now = inside(&self.seen, folder).map(|(path, _)| path);
        let paths: BTreeSet<&PathBuf> = now.chain(flushed.keys()).collect();
        for path in paths {
            let names = if left.takes_name(path) {
                &self.seen
            } else {
                flushed
            };
            let copy = copy.join(path.file_name().unwrap());
            match names.get(path) {
                None => {}
                Some(Thing::Folder) => {
                    fs::create_dir(&copy).unwrap();
                    self.leave(path, &copy, left);
                }
                Some(Thing::File(file)) => {
                    let File { content, flushed } = &self.files[*file];
                    let is_whole = *flushed || left.takes_content(path);
                    let length = if is_whole {
                        content.len()
                    } else {
                        content.len() / 2
                    };
                    fs::write(copy, &content[..length]).unwrap();
                }
            }
        }
    }
}

impl Thing {
    fn file(&self) -> Option<usize> {
        match self {
            Self::Folder => None,
            Self::File(file) => Some(*file),
        }
    }
}

fn inside<'a>(
    names: &'a Names,
    folder: &'a Path,
) -> impl Iterator<Item = (&'a PathBuf, &'a Thing)> {
    names
        .iter()
        .filter(move |(path, _)| path.parent() == Some(folder))
}

impl Disk for ForgetfulDisk {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        let mut state = self.change(path)?;
        state.has_place()?;
        let free = state.space.saturating_sub(state.used());
        let written = &content[..content.len().min(free)];
        let created = SystemDisk.create(path, written)?;
        state.add(path, written.to_vec(), false);
        if written.len() < content.len() {
            return Err(state.full.into());
        }
        Ok(created)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        let mut state = self.change(file.path())?;
        if let Fault::FullAtFlush(space) = state.fault
            && state.used() > space
        {
            return Err(state.full.into());
        }
        if let Some(Thing::File(file)) = state.seen.get(file.path()).copied() {
            state.files[file].flushed = true;
        }
        Ok(())
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        if let Some(Thing::File(file)) = state.seen.get(path).copied() {
            state.files[file].flushed = true;
        }
        Ok(())
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut state = self.change(to)?;
        SystemDisk.replace(from, to)?;
        let file = state.seen.remove(from).unwrap();
        state.seen.insert(to.to_owned(), file);
        Ok(())
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut state = self.change(to)?;
        if state.fault == Fault::NoLinks {
            return Err(ErrorKind::Unsupported.into());
        }
        if let Fault::TakenAtLink(name) = state.fault
            && to.ends_with(name)
        {
            fs::write(to, "of somebody")?;
        }
        SystemDisk.link(from, to)?;
        let file = state.seen[from];
        state.seen.insert(to.to_owned(), file);
        Ok(())
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        SystemDisk.remove(path)?;
        state.seen.remove(path);
        Ok(())
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        if state.fault == Fault::KeyAtFolder {
            fs::write(path.join("audit.key"), "of somebody")?;
        }
        state.has_place()?;
        SystemDisk.make_folder(path)?;
        state.seen.insert(path.to_owned(), Thing::Folder);
        // What an earlier folder with this name held is not of this one.
        state.flushed.remove(path);
        Ok(())
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        SystemDisk.remove_folder(path)?;
        state.seen.remove(path);
        Ok(())
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        self.change(path)?.flush(path);
        Ok(())
    }

    fn names(&self, path: &Path) -> io::Result<Vec<String>> {
        drop(self.see(path)?);
        SystemDisk.names(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let mut state = self.see(path)?;
        let read = SystemDisk.read(path)?;
        state.read = state.read.saturating_add(read.len());
        Ok(read)
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        drop(self.see(path)?);
        SystemDisk.target(path)
    }

    fn look(&self, path: &Path) -> io::Result<Looked> {
        // Without permission for a thing, what it is can still be seen.
        if let Fault::Denied(_) | Fault::Unreadable(_) = self.state().fault {
            return SystemDisk.look(path);
        }
        let fault = self.see(path)?.fault;
        if fault == Fault::NewerAtLock && path.ends_with("lock") {
            fs::write(path.with_file_name("format"), "nucifraga 2\n")?;
        }
        SystemDisk.look(path)
    }
}
