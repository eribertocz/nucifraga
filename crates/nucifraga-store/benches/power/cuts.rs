//! A disk whose power is cut after each call that changes it.

use std::ffi::OsString;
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
    /// What may be found in it.
    pub(crate) admitted: Vec<Held>,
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
    /// Nothing is cut until a file takes this name.
    waits_for: Option<&'static str>,
    calls: usize,
    cuts: Vec<Cut>,
    admitted: Vec<Held>,
}

impl CuttingDisk {
    pub(crate) fn new(volume: Arc<Volume>, forgets: Forgets) -> Self {
        Self {
            volume,
            forgets,
            // Until the first act, nothing is held.
            seen: Arc::new(Mutex::new(Seen {
                admitted: vec![Held::default()],
                ..Seen::default()
            })),
        }
    }

    /// One that is cut only from when a file has this name.
    pub(crate) fn since(volume: Arc<Volume>, forgets: Forgets, name: &'static str) -> Self {
        let disk = Self::new(volume, forgets);
        disk.seen().waits_for = Some(name);
        disk
    }

    /// From now on, a cut may leave what was confirmed, or that with what is being written.
    pub(crate) fn begin(&self, confirmed: Held, next: Held) {
        self.seen().admitted = vec![confirmed, next];
    }

    /// An act was confirmed, and it is cut at once. Until the next one begins, nothing else may be left.
    pub(crate) fn confirm(&self, held: Held) -> io::Result<()> {
        self.seen().admitted = vec![held];
        self.cut("confirming an act")
    }

    /// How many calls there were, and the cuts that are not the same as another one.
    pub(crate) fn take_cuts(&self) -> (usize, Vec<Cut>) {
        let seen = std::mem::take(&mut *self.seen());
        (seen.calls, seen.cuts)
    }

    /// Keeps what the disk has received. If it is the same as in the last cut, that one has to be good for both, and where
    /// nothing can be, each one is looked at.
    fn cut(&self, call: &str) -> io::Result<()> {
        let mut seen = self.seen();
        seen.calls = seen.calls.saturating_add(1);
        let (number, admitted) = (seen.calls, seen.admitted.clone());
        let image = self.volume.copy(number)?;
        if let Some(last) = seen.cuts.last_mut()
            && last.admitted.iter().any(|held| admitted.contains(held))
            && fs::read(&last.image)? == fs::read(&image)?
        {
            last.admitted.retain(|held| admitted.contains(held));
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

    /// A disk that forgets is cut only after what it confirmed.
    fn after(&self, call: &str) -> io::Result<()> {
        match self.forgets {
            Forgets::Nothing if self.seen().waits_for.is_none() => self.cut(call),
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
        let mut seen = self.seen();
        let was_awaited = |name: &mut &str| to.ends_with(&**name);
        seen.waits_for.take_if(was_awaited);
        drop(seen);
        self.after("replacing")
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.move_to(from, to)?;
        self.after("moving")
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

    fn names(&self, path: &Path) -> io::Result<Vec<OsString>> {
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
