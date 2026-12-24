//! A disk whose power is cut after each call.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use nucifraga_store::{Created, Disk, SystemDisk};

use super::volume::Volume;

/// What a cut leaves.
pub(crate) struct Cut {
    /// The last call that ended.
    pub(crate) call: String,
    /// What the disk had received.
    pub(crate) image: PathBuf,
    /// What had been confirmed to whoever writes.
    pub(crate) confirmed: Vec<String>,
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

pub(crate) struct CuttingDisk<'a> {
    volume: &'a Volume,
    forgets: Forgets,
    seen: Mutex<Seen>,
}

#[derive(Default)]
struct Seen {
    cuts: Vec<Cut>,
    confirmed: Vec<String>,
}

impl<'a> CuttingDisk<'a> {
    pub(crate) fn new(volume: &'a Volume, forgets: Forgets) -> Self {
        Self {
            volume,
            forgets,
            seen: Mutex::default(),
        }
    }

    /// Whoever writes was told that this is on disk.
    pub(crate) fn confirm(&self, path: String) -> io::Result<()> {
        self.seen().confirmed.push(path);
        self.cut("confirming")
    }

    pub(crate) fn into_cuts(self) -> Vec<Cut> {
        self.seen
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner)
            .cuts
    }

    fn seen(&self) -> MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn cut(&self, call: &str) -> io::Result<()> {
        let mut seen = self.seen();
        let number = seen.cuts.len().saturating_add(1);
        let cut = Cut {
            call: format!("{number}, {call}"),
            image: self.volume.copy(number)?,
            confirmed: seen.confirmed.clone(),
        };
        seen.cuts.push(cut);
        Ok(())
    }
}

impl Disk for CuttingDisk<'_> {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        let created = SystemDisk.create(path, content)?;
        self.cut("creating a file").map(|()| created)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        if !matches!(self.forgets, Forgets::ToFlush | Forgets::ToFlushFiles) {
            SystemDisk.flush(file)?;
        }
        self.cut("flushing a file")
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.link(from, to)?;
        self.cut("linking")
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        SystemDisk.remove(path)?;
        self.cut("removing a name")
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.make_folder(path)?;
        self.cut("making a folder")
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        if !matches!(self.forgets, Forgets::ToFlush | Forgets::ToFlushFolders) {
            SystemDisk.flush_folder(path)?;
        }
        self.cut("flushing a folder")
    }
}
