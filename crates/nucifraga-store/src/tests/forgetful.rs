//! A disk that keeps after a cut only what the system promised: the content of a file that was flushed, and the names of a
//! folder that was flushed. The rest may be there or not, so a cut leaves several disks.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use super::scratch::Scratch;
use crate::{Created, Disk, SystemDisk};

pub(super) struct ForgetfulDisk {
    state: Mutex<State>,
}

struct State {
    /// How many calls there are until the cut.
    calls: usize,
    /// What the system shows, by its path.
    seen: Names,
    /// The names that each folder had when it was flushed.
    flushed: BTreeMap<PathBuf, Names>,
    files: Vec<File>,
}

type Names = BTreeMap<PathBuf, Thing>;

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

/// What a cut may leave of what was not flushed.
#[derive(Clone, Copy, Debug)]
pub(super) enum Left {
    Nothing,
    /// The names, and only half of what the files held.
    Names,
    Everything,
}

impl Left {
    pub(super) const ALL: [Self; 3] = [Self::Nothing, Self::Names, Self::Everything];
}

impl ForgetfulDisk {
    /// One whose power is cut after so many calls.
    pub(super) fn new(calls: usize) -> Self {
        Self {
            state: Mutex::new(State {
                calls,
                seen: Names::new(),
                flushed: BTreeMap::new(),
                files: Vec::new(),
            }),
        }
    }

    /// The process begins again and the computer does not: nothing is lost, and nothing is flushed.
    pub(super) fn begin_again(&self, calls: usize) {
        self.state().calls = calls;
    }

    /// Whether the power was cut.
    pub(super) fn is_cut(&self) -> bool {
        self.state().calls == 0
    }

    /// What there is in the folder `storage` after the cut.
    pub(super) fn after_the_cut(&self, storage: &Path, left: Left) -> Scratch {
        let state = self.state();
        let scratch = Scratch::new();
        state.leave(storage, scratch.path(), left);
        scratch
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// Counts a call, and refuses it if there is no power.
    fn call(&self) -> io::Result<MutexGuard<'_, State>> {
        let mut state = self.state();
        state.calls = match state.calls {
            0 => return Err(io::Error::other("the power was cut")),
            calls => calls.saturating_sub(1),
        };
        Ok(state)
    }
}

impl State {
    fn leave(&self, folder: &Path, copy: &Path, left: Left) {
        let nothing = Names::new();
        let names = match left {
            Left::Nothing => self.flushed.get(folder).unwrap_or(&nothing),
            Left::Names | Left::Everything => &self.seen,
        };
        for (path, thing) in names
            .iter()
            .filter(|(path, _)| path.parent() == Some(folder))
        {
            let copy = copy.join(path.file_name().unwrap());
            match thing {
                Thing::Folder => {
                    fs::create_dir(&copy).unwrap();
                    self.leave(path, &copy, left);
                }
                Thing::File(file) => fs::write(copy, self.files[*file].left(left)).unwrap(),
            }
        }
    }
}

impl File {
    fn left(&self, left: Left) -> &[u8] {
        match left {
            Left::Nothing | Left::Names if !self.flushed => &self.content[..self.content.len() / 2],
            _ => &self.content,
        }
    }
}

impl Disk for ForgetfulDisk {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        let mut state = self.call()?;
        let created = SystemDisk.create(path, content)?;
        let file = Thing::File(state.files.len());
        state.files.push(File {
            content: content.to_vec(),
            flushed: false,
        });
        state.seen.insert(path.to_owned(), file);
        Ok(created)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        let mut state = self.call()?;
        if let Some(Thing::File(file)) = state.seen.get(file.path()).copied() {
            state.files[file].flushed = true;
        }
        Ok(())
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        let mut state = self.call()?;
        SystemDisk.link(from, to)?;
        let file = state.seen[from];
        state.seen.insert(to.to_owned(), file);
        Ok(())
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        let mut state = self.call()?;
        SystemDisk.remove(path)?;
        state.seen.remove(path);
        Ok(())
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        let mut state = self.call()?;
        SystemDisk.make_folder(path)?;
        state.seen.insert(path.to_owned(), Thing::Folder);
        Ok(())
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        let mut state = self.call()?;
        let names = state
            .seen
            .iter()
            .filter(|(name, _)| name.parent() == Some(path));
        let names = names.map(|(name, thing)| (name.clone(), *thing)).collect();
        state.flushed.insert(path.to_owned(), names);
        Ok(())
    }
}
