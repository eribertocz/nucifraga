//! A disk whose power is cut after each call that changes it.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use nucifraga_store::{Created, Disk, SystemDisk};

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

    pub(crate) fn take_cuts(&self) -> Vec<Cut> {
        std::mem::take(&mut self.seen().cuts)
    }

    pub(crate) fn cut(&self, call: &str) -> io::Result<()> {
        let mut seen = self.seen();
        let number = seen.cuts.len().saturating_add(1);
        let cut = Cut {
            call: format!("{number}, {call}"),
            image: self.volume.copy(number)?,
            admitted: seen.admitted,
        };
        seen.cuts.push(cut);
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

    fn length(&self, path: &Path) -> io::Result<u64> {
        SystemDisk.length(path)
    }
}
