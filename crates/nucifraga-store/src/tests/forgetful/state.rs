//! What the disk of the tests holds: what everybody sees, and what a cut leaves of it.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{Fault, Left};
use crate::Created;

pub(super) struct State {
    pub(super) fault: Fault,
    /// How many bytes its files may have together, if there is a limit.
    pub(super) space: Option<usize>,
    /// How many files and folders it may have, if there is a limit.
    pub(super) places: Option<usize>,
    /// What a full disk says.
    pub(super) full: ErrorKind,
    /// How many bytes were read.
    pub(super) read: usize,
    /// The folder of which it knows. Those above are there, and nobody asks more of them.
    pub(super) root: PathBuf,
    /// What the system shows, by its folder.
    pub(super) seen: BTreeMap<PathBuf, Names>,
    /// What each folder had when it was flushed.
    pub(super) flushed: BTreeMap<PathBuf, Names>,
    pub(super) files: Vec<File>,
    /// Where somebody looked for the lock, which is in the true disk.
    pub(super) lock: Option<PathBuf>,
    /// Of which path and of which file is each one that was created and not flushed, by the path of its `Created`.
    pub(super) created: BTreeMap<PathBuf, (PathBuf, usize)>,
    /// Those that were flushed, which are used again: making one is two calls to the true disk.
    pub(super) spare: Vec<Created>,
}

pub(super) type Names = BTreeMap<OsString, Thing>;

#[derive(Clone, Copy)]
pub(super) enum Thing {
    Folder,
    /// By its place in the list of files: two names may be of the same one.
    File(usize),
}

pub(super) struct File {
    pub(super) content: Vec<u8>,
    pub(super) flushed: bool,
}

impl State {
    pub(super) fn new(root: &Path, fault: Fault) -> Self {
        Self {
            fault,
            space: None,
            places: None,
            full: ErrorKind::StorageFull,
            read: 0,
            root: root.to_owned(),
            seen: BTreeMap::new(),
            flushed: BTreeMap::new(),
            files: Vec::new(),
            lock: None,
            created: BTreeMap::new(),
            spare: Vec::new(),
        }
    }

    /// Without the links, which `target` looks for in the true disk.
    pub(super) fn learn(&mut self, folder: &Path) {
        let mut names = Names::new();
        for entry in fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let thing = if path.is_symlink() {
                continue;
            } else if path.is_dir() {
                self.learn(&path);
                Thing::Folder
            } else {
                self.add(fs::read(&path).unwrap(), true)
            };
            names.insert(entry.file_name(), thing);
        }
        self.know(folder, names);
    }

    /// A folder with all its names flushed.
    pub(super) fn know(&mut self, folder: &Path, names: Names) {
        self.flushed.insert(folder.to_owned(), names.clone());
        self.seen.insert(folder.to_owned(), names);
    }

    pub(super) fn add(&mut self, content: Vec<u8>, flushed: bool) -> Thing {
        let file = Thing::File(self.files.len());
        self.files.push(File { content, flushed });
        file
    }

    pub(super) fn write(&mut self, path: &Path, content: &[u8]) {
        let file = self.add(content.to_vec(), true);
        let (folder, name) = divided(path);
        for all in [&mut self.seen, &mut self.flushed] {
            let names = all.entry(folder.to_owned()).or_default();
            names.insert(name.clone(), file);
        }
    }

    /// What has this name.
    pub(super) fn find(&self, path: &Path) -> io::Result<Thing> {
        if self.root.starts_with(path) {
            return Ok(Thing::Folder);
        }
        let (folder, name) = divided(path);
        let found = self.folder(folder)?.get(&name);
        found.copied().ok_or(ErrorKind::NotFound.into())
    }

    pub(super) fn file(&self, path: &Path) -> io::Result<usize> {
        self.find(path)?
            .file()
            .ok_or(ErrorKind::IsADirectory.into())
    }

    pub(super) fn folder(&self, path: &Path) -> io::Result<&Names> {
        match self.seen.get(path) {
            Some(names) => Ok(names),
            None => self.find(path).and(Err(ErrorKind::NotADirectory.into())),
        }
    }

    /// Whether a name may be given.
    pub(super) fn is_free(&self, path: &Path) -> io::Result<()> {
        match self.find(path) {
            Ok(_) => Err(ErrorKind::AlreadyExists.into()),
            Err(_) => self.folder(divided(path).0).map(drop),
        }
    }

    pub(super) fn give(&mut self, path: &Path, thing: Thing) {
        let (folder, name) = divided(path);
        self.seen.get_mut(folder).unwrap().insert(name, thing);
    }

    pub(super) fn take(&mut self, path: &Path) {
        let (folder, name) = divided(path);
        self.seen.get_mut(folder).unwrap().remove(&name);
    }

    pub(super) fn is_let(&self, path: &Path) -> io::Result<()> {
        match self.fault {
            Fault::Denied(name) if path.ends_with(name) => Err(ErrorKind::PermissionDenied.into()),
            Fault::Unreadable(name) if path.ends_with(name) => {
                Err(io::Error::other("this part of the disk fails"))
            }
            _ => Ok(()),
        }
    }

    /// The names of all that takes a place, and the files, each one once.
    pub(super) fn places_used(&self) -> usize {
        self.seen.len().saturating_add(self.files_used().len())
    }

    /// What a file takes comes back only when the disk no longer has its name.
    pub(super) fn files_used(&self) -> BTreeSet<usize> {
        let folders = self.seen.values().chain(self.flushed.values());
        let things = folders.flat_map(Names::values);
        things.filter_map(|thing| thing.file()).collect()
    }

    pub(super) fn has_place(&self) -> io::Result<()> {
        match self.places {
            Some(places) if self.places_used() >= places => Err(self.full.into()),
            _ => Ok(()),
        }
    }

    pub(super) fn used(&self) -> usize {
        let files = self.files_used().into_iter();
        files.map(|file| self.files[file].content.len()).sum()
    }

    /// Puts what is left of a folder in another disk. A name that is there now and was not when it was flushed, or the
    /// contrary, may be left or not.
    pub(super) fn leave(&self, folder: &Path, left: Left, cut: &mut Self) {
        let nothing = Names::new();
        let [now, flushed] = [&self.seen, &self.flushed].map(|all| all.get(folder));
        let [now, flushed] = [now, flushed].map(|names| names.unwrap_or(&nothing));
        let mut names = Names::new();
        let all: BTreeSet<_> = now.keys().chain(flushed.keys()).collect();
        for name in all.into_iter().filter(|name| *name != "lock") {
            let path = folder.join(name);
            let from = if left.takes_name(&path) { now } else { flushed };
            let thing = match from.get(name) {
                None => continue,
                Some(Thing::Folder) => {
                    self.leave(&path, left, cut);
                    Thing::Folder
                }
                Some(Thing::File(file)) => {
                    let File { content, flushed } = &self.files[*file];
                    let is_whole = *flushed || left.takes_content(&path);
                    let length = if is_whole {
                        content.len()
                    } else {
                        content.len() / 2
                    };
                    cut.add(content[..length].to_vec(), true)
                }
            };
            names.insert(name.clone(), thing);
        }
        cut.know(folder, names);
    }
}

impl Thing {
    pub(super) fn file(self) -> Option<usize> {
        match self {
            Self::Folder => None,
            Self::File(file) => Some(file),
        }
    }
}

fn divided(path: &Path) -> (&Path, OsString) {
    let [folder, name] = [path.parent().map(Path::as_os_str), path.file_name()].map(Option::unwrap);
    (Path::new(folder), name.to_owned())
}
