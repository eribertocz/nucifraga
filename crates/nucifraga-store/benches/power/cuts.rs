//! A disk whose power is cut after each call that changes it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use nucifraga_store::{Created, Disk, SystemDisk, Thing};

use super::storage::Held;
use super::volume::Volume;

/// What a cut leaves.
pub(crate) struct Cut {
    /// The last call that ended.
    pub(crate) call: String,
    /// What the disk had received.
    pub(crate) image: PathBuf,
    /// What had been confirmed to whoever writes, and that with what they were writing.
    pub(crate) admitted: [Held; 2],
}

/// What a disk says that it does and does not, to see that it is noticed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Forgets {
    Nothing,
    ToFlushFolders,
    ToFlushFiles,
    ToFlush,
}

impl Forgets {
    pub(crate) const ALL: [Self; 4] = [
        Self::Nothing,
        Self::ToFlushFolders,
        Self::ToFlushFiles,
        Self::ToFlush,
    ];
}

/// Who keeps one of its copies sees what the storage does with the other.
#[derive(Clone)]
pub(crate) struct CuttingDisk {
    volume: Arc<Volume>,
    forgets: Forgets,
    seen: Arc<Mutex<Seen>>,
}

#[derive(Default)]
struct Seen {
    calls: usize,
    cuts: Vec<Cut>,
    admitted: [Held; 2],
}

impl CuttingDisk {
    pub(crate) fn new(volume: Arc<Volume>, forgets: Forgets) -> Self {
        Self {
            volume,
            forgets,
            seen: Arc::default(),
        }
    }

    /// From now on, this is what may be left.
    pub(crate) fn expect(&self, admitted: [Held; 2]) {
        self.seen().admitted = admitted;
    }

    /// How many calls there were, and the cuts that are not the same as another one.
    pub(crate) fn take_cuts(&self) -> (usize, Vec<Cut>) {
        let seen = std::mem::take(&mut *self.seen());
        (seen.calls, seen.cuts)
    }

    /// Keeps what the disk has received, if it is not the same as in the last cut.
    pub(crate) fn cut(&self, call: &str) -> io::Result<()> {
        let mut seen = self.seen();
        seen.calls = seen.calls.saturating_add(1);
        let (number, admitted) = (seen.calls, seen.admitted);
        let image = self.volume.copy(number)?;
        if let Some(last) = seen.cuts.last()
            && last.admitted == admitted
            && fs::read(&last.image)? == fs::read(&image)?
        {
            return fs::remove_file(image);
        }
        let call = format!("{number}, {call}");
        seen.cuts.push(Cut {
            call,
            image,
            admitted,
        });
        Ok(())
    }

    /// Of a disk that forgets only the last cut is looked at: by then all was confirmed.
    fn after(&self, call: &str) -> io::Result<()> {
        match self.forgets {
            Forgets::Nothing => self.cut(call),
            _ => Ok(()),
        }
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Disk for CuttingDisk {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        let created = SystemDisk.create(path, content)?;
        self.after("creating a file").map(|()| created)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        if !matches!(self.forgets, Forgets::ToFlush | Forgets::ToFlushFiles) {
            SystemDisk.flush(file)?;
        }
        self.after("flushing a file")
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        SystemDisk.flush_file(path)?;
        self.after("flushing a file of somebody else")
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.replace(from, to)?;
        self.after("replacing")
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.link(from, to)?;
        self.after("linking")
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        SystemDisk.remove(path)?;
        self.after("removing a name")
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.make_folder(path)?;
        self.after("making a folder")
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.remove_folder(path)?;
        self.after("removing a folder")
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        if !matches!(self.forgets, Forgets::ToFlush | Forgets::ToFlushFolders) {
            SystemDisk.flush_folder(path)?;
        }
        self.after("flushing a folder")
    }

    fn names(&self, path: &Path) -> io::Result<Vec<String>> {
        SystemDisk.names(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        SystemDisk.read(path)
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        SystemDisk.target(path)
    }

    fn look(&self, path: &Path) -> io::Result<Thing> {
        SystemDisk.look(path)
    }
}
