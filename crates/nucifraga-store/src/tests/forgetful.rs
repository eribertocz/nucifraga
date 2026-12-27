//! A disk that keeps after a cut only what the system promised: the content of a file that was flushed, and the names of a
//! folder that was flushed. The rest may be there or not, so a cut leaves several disks. It is all in memory: a true disk
//! would be most of what the tests take. `same` compares its answers with those of the true one.

mod same;
mod state;

use std::ffi::OsString;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use self::state::{Move, Names, State, Thing};
use super::invented::{Scratch, next};
use crate::{Created, Disk, SystemDisk, Thing as Looked};

/// Who keeps one of its copies sees what the storage does with the others.
#[derive(Clone)]
pub(super) struct ForgetfulDisk(Arc<Mutex<State>>);

/// What goes wrong. The calls that change something are counted, and `BlindOnce` counts the others.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Fault {
    None,
    /// The power is cut after so many calls.
    Cut(usize),
    /// After so many calls one is refused, and the others are not.
    Once(usize, ErrorKind),
    /// After so many calls one is refused, and so many after it the power is cut. If it was to flush a folder, it is on disk
    /// all the same: that it was refused says nothing.
    OnceAndCut(usize, usize),
    /// After so many calls of any kind one is refused, and the others are not.
    AnyOnce(usize),
    /// After so many looks at the disk one is refused, and the others are not.
    BlindOnce(usize),
    /// No file has two names.
    NoLinks,
    /// Nobody may read, write nor flush what has this name.
    Denied(&'static str),
    /// Nobody may list this folder nor reach what is inside.
    Closed(&'static str),
    /// The part of the disk that has what has this name fails.
    Unreadable(&'static str),
    /// It is read, and nobody writes in it.
    ReadOnly,
    /// It says that it has no room only when a file is flushed, and this is all that it has.
    FullAtFlush(usize),
    /// A later version writes its number when the lock is looked at.
    NewerAtLock,
    /// Somebody else makes a file with this name when the lock of whoever copies is looked at.
    MadeAtCopying(&'static str),
    /// Somebody else takes this name just before it is given to a file.
    TakenAtLink(&'static str),
    /// Somebody else makes `audit.key` when a folder that was already there is made.
    KeyAtFolder,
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

    /// How many of the moves that were not flushed were done. The system does them in their order.
    fn takes_moves(self, moves: &[Move]) -> usize {
        match self {
            Self::Nothing => 0,
            Self::Names | Self::Everything => moves.len(),
            Self::Some(_) => {
                let taken = moves.iter().take_while(|one| self.takes_name(&one.to));
                taken.count()
            }
        }
    }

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
    /// A disk with what a true folder holds, all of it flushed. Nothing of what happens to it is seen in the true one.
    pub(super) fn over(storage: &Path, fault: Fault) -> Self {
        let mut state = State::new(storage, fault);
        state.learn(storage);
        Self(Arc::new(Mutex::new(state)))
    }

    pub(super) fn put(&self, fault: Fault) {
        self.state().fault = fault;
    }

    /// The path of the call that was refused `Once`. Of a move, the one that it had.
    pub(super) fn refused(&self) -> Option<PathBuf> {
        self.state().refused.clone()
    }

    /// What is still to go wrong.
    pub(super) fn fault(&self) -> Fault {
        self.state().fault
    }

    /// From now on it has only this space left.
    pub(super) fn leave_space(&self, bytes: usize) {
        let mut state = self.state();
        state.space = Some(state.used().saturating_add(bytes));
    }

    /// From now on it has room only for so many files and folders more.
    pub(super) fn leave_places(&self, places: usize) {
        let mut state = self.state();
        state.places = Some(state.places_used().saturating_add(places));
    }

    /// How many files and folders more there is room for, if it has a limit.
    pub(super) fn places_left(&self) -> Option<usize> {
        let state = self.state();
        let places = state.places?;
        Some(places.saturating_sub(state.places_used()))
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

    /// The disk that there is after a cut now, without the lock, so the next start has to make it. Whoever opens it closes
    /// this one before, because the lock is a true one.
    pub(super) fn after_a_cut(&self, left: Left) -> Self {
        let state = self.state();
        // Where the tests have a storage. That of another turn may be there.
        for lock in ["lock", "storage/lock"] {
            fs::remove_file(state.root.join(lock)).unwrap_or_default();
        }
        let mut cut = State::new(&state.root, Fault::None);
        let left_by_moves = (!state.moves.is_empty()).then(|| state.with_moves(left));
        let whole = left_by_moves.as_ref().unwrap_or(&state);
        whole.leave(&state.root, left, &mut cut);
        Self(Arc::new(Mutex::new(cut)))
    }

    /// The same disk after its process was killed: what was not flushed is still seen, and is still not on disk.
    pub(super) fn after_being_killed(&self) -> Self {
        Self(Arc::new(Mutex::new(self.state().as_it_is())))
    }

    /// The same disk, with what is not flushed too, for a test that has another folder.
    pub(super) fn within(&self, root: &Path) -> Self {
        Self(Arc::new(Mutex::new(self.state().within(root))))
    }

    /// A true folder with what this one shows.
    pub(super) fn copied(&self) -> Scratch {
        let scratch = Scratch::new();
        let state = self.state();
        for (folder, names) in &state.seen {
            let copy = scratch
                .path()
                .join(folder.strip_prefix(&state.root).unwrap());
            fs::create_dir_all(&copy).unwrap();
            for (name, thing) in names {
                if let Thing::File(file) = thing {
                    fs::write(copy.join(name), &*state.files[*file].content).unwrap();
                }
            }
        }
        scratch
    }

    /// Somebody else writes a file, and it is on disk.
    pub(super) fn write(&self, path: &Path, content: impl AsRef<[u8]>) {
        self.state().write(path, content.as_ref());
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
                state.refused = Some(path.to_owned());
                return Err(reason.into());
            }
            Fault::OnceAndCut(0, cut) => {
                state.fault = Fault::Cut(cut);
                return Err(io::Error::other("the disk refuses"));
            }
            Fault::OnceAndCut(calls, cut) => Fault::OnceAndCut(calls.saturating_sub(1), cut),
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

/// Only the true disk gives one, which has an open file: here it only says which one it is.
fn created() -> io::Result<Created> {
    let name = format!("nucifraga-created-{}-{}", std::process::id(), next());
    let created = SystemDisk.create(&std::env::temp_dir().join(name), b"")?;
    SystemDisk.remove(created.path())?;
    Ok(created)
}

impl Disk for ForgetfulDisk {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        let mut state = self.change(path)?;
        state.is_free(path)?;
        state.has_place()?;
        let free = state.space.map(|space| space.saturating_sub(state.used()));
        let length = free.map_or(content.len(), |free| free.min(content.len()));
        let written = &content[..length];
        let number = state.files.len();
        let file = state.add(written.to_vec(), false);
        state.give(path, file);
        if written.len() < content.len() {
            return Err(state.full.into());
        }
        let created = state.spare.pop().map_or_else(created, Ok)?;
        let this = created.path().to_owned();
        state.created.insert(this, (path.to_owned(), number));
        Ok(created)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        let (path, number) = self.state().created[file.path()].clone();
        self.state().spare.push(file);
        let mut state = self.change(&path)?;
        if let Fault::FullAtFlush(space) = state.fault
            && state.used() > space
        {
            return Err(state.full.into());
        }
        state.files[number].flushed = true;
        Ok(())
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        if let Thing::File(file) = state.find(path)? {
            state.files[file].flushed = true;
        }
        Ok(())
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut state = self.change(to)?;
        let file = Thing::File(state.file(from)?);
        if state.is_free(to).is_err() {
            state.file(to)?;
        }
        state.take(from);
        state.give(to, file);
        Ok(())
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut state = self.change(from)?;
        state.find(from)?;
        state.is_free(to)?;
        state.carry(from, to);
        state.moves.push(Move::new(from, to));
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
            state.write(to, b"of somebody");
        }
        let file = Thing::File(state.file(from)?);
        state.is_free(to)?;
        state.give(to, file);
        Ok(())
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        state.file(path)?;
        state.take(path);
        Ok(())
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        if state.fault == Fault::KeyAtFolder {
            state.write(&path.join("audit.key"), b"of somebody");
        }
        state.is_free(path)?;
        state.has_place()?;
        state.give(path, Thing::Folder);
        state.seen.insert(path.to_owned(), Names::new());
        // What an earlier folder with this name held is not of this one.
        state.flushed.remove(path);
        Ok(())
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        let mut state = self.change(path)?;
        if !state.folder(path)?.is_empty() {
            return Err(ErrorKind::DirectoryNotEmpty.into());
        }
        state.take(path);
        state.seen.remove(path);
        Ok(())
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        if matches!(self.fault(), Fault::OnceAndCut(0, _)) {
            self.state().flush_folder(path)?;
        }
        self.change(path)?.flush_folder(path)
    }

    fn names(&self, path: &Path) -> io::Result<Vec<OsString>> {
        let state = self.see(path)?;
        Ok(state.folder(path)?.keys().cloned().collect())
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let mut state = self.see(path)?;
        let read = state.files[state.file(path)?].content.to_vec();
        state.read = state.read.saturating_add(read.len());
        Ok(read)
    }

    /// Links are only in the true disk.
    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        match self.see(path)?.find(path) {
            Ok(_) => Ok(None),
            Err(missing) => match SystemDisk.target(path) {
                Ok(Some(target)) => Ok(Some(target)),
                _ => Err(missing),
            },
        }
    }

    fn look(&self, path: &Path) -> io::Result<Looked> {
        let fault = self.state().fault;
        // Without permission for a thing, what it is can still be seen.
        let mut state = match fault {
            Fault::Denied(_) | Fault::Unreadable(_) => self.state(),
            // That it is there, whoever reaches the one above sees it.
            Fault::Closed(name) if path.ends_with(name) => self.state(),
            _ => self.see(path)?,
        };
        if let Fault::MadeAtCopying(name) = state.fault
            && path.ends_with("copying")
        {
            state.write(&path.with_file_name(name), b"of somebody");
        }
        if path.ends_with("lock") {
            if state.fault == Fault::NewerAtLock {
                state.write(&path.with_file_name("format"), b"nucifraga 2\n");
            }
            // It is not made through this disk, because it is a lock of the system.
            if state.is_free(path).is_ok() && SystemDisk.look(path).is_ok() {
                let lock = state.add(Vec::new(), true);
                state.give(path, lock);
            }
        }
        Ok(match state.find(path)? {
            Thing::Folder => Looked::Folder,
            Thing::File(file) => {
                let length = state.files[file].content.len() as u64;
                let allocated = length;
                Looked::File { length, allocated }
            }
        })
    }
}
