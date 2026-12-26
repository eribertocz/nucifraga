//! A copy while it is written, in a folder that may be on a disk of any kind: no file has two names in it (STO-4.1).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::mem;

use nucifraga_contracts::{Hash, Whole};

use crate::at_once::{at_once, flushes_at_once};
use crate::disk::Created;
use crate::files::{Files, STORAGE, found};

/// How many files are written before they are flushed. Until then they are open, and some systems let a process have only
/// 64, with what it already has.
pub(crate) const IN_A_ROUND: usize = 32;

/// What was written of a file.
pub(crate) struct Written {
    pub(crate) size: Whole<0, 9_007_199_254_740_991>,
    pub(crate) hash: Hash,
}

/// Only what it wrote is ever taken away.
pub(crate) struct Copy {
    pub(crate) files: Files,
    written: BTreeMap<String, Written>,
    folders: BTreeSet<String>,
    /// Those that nobody has flushed yet.
    waiting: Vec<Created>,
    /// The files that go after all the others.
    last: Vec<&'static str>,
}

impl Copy {
    /// In a folder that is there.
    pub(crate) fn new(files: Files) -> Self {
        Self {
            files,
            written: BTreeMap::new(),
            folders: BTreeSet::new(),
            waiting: Vec::new(),
            last: Vec::new(),
        }
    }

    /// Every file that it has, by its path.
    pub(crate) fn written(&self) -> &BTreeMap<String, Written> {
        &self.written
    }

    /// Writes a file, which is flushed with others before the end. Its folder is flushed at the end.
    ///
    /// # Errors
    ///
    /// The disk refuses it, or one that was waiting.
    pub(crate) fn put(&mut self, path: String, content: &[u8]) -> io::Result<()> {
        if let Some((folder, _)) = path.rsplit_once('/') {
            self.make(folder)?;
        }
        let created = self.files.disk.create(&self.files.at(&path), content);
        if matches!(&created, Err(taken) if taken.kind() == ErrorKind::AlreadyExists) {
            // It is of somebody else.
            return created.map(drop);
        }
        let size = i64::try_from(content.len()).ok();
        let size = size.and_then(|size| Whole::new(size).ok());
        let written = Written {
            size: size.ok_or(ErrorKind::FileTooLarge)?,
            hash: Hash::of_bytes(content),
        };
        self.written.insert(path, written);
        self.waiting.push(created?);
        if self.waiting.len() < IN_A_ROUND {
            return Ok(());
        }
        self.flush_waiting()
    }

    fn flush_waiting(&mut self) -> io::Result<()> {
        let waiting = mem::take(&mut self.waiting);
        at_once(flushes_at_once(), waiting, |file| {
            self.files.disk.flush(file)
        })
    }

    fn make(&mut self, folder: &str) -> io::Result<()> {
        if self.folders.contains(folder) {
            return Ok(());
        }
        if let Some((above, _)) = folder.rsplit_once('/') {
            self.make(above)?;
        }
        self.files.disk.make_folder(&self.files.at(folder))?;
        self.folders.insert(folder.to_owned());
        Ok(())
    }

    /// Writes one of the files that go after all the others, whole or not at all, and leaves it on disk.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn put_last(&mut self, name: &'static str, content: &[u8]) -> io::Result<()> {
        // Before, because it may be there although the disk refused it.
        self.last.push(name);
        self.files.replace(STORAGE, name, content)
    }

    /// Whether it has something in this folder.
    pub(crate) fn has(&self, folder: &str) -> bool {
        self.folders.contains(folder)
    }

    /// Takes away all that it wrote in a folder, and the folder; or the file that it wrote in its place.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn take_out(&mut self, folder: &str) -> io::Result<()> {
        // Some systems do not take away what is open.
        self.flush_waiting()?;
        let inside = format!("{folder}/");
        let paths = self.written.range(inside.clone()..);
        let paths = paths.map(|(path, _)| path);
        let paths = paths.take_while(|path| path.starts_with(&inside));
        let itself = self.written.get_key_value(folder).map(|(path, _)| path);
        let paths: Vec<String> = paths.chain(itself).cloned().collect();
        for path in paths {
            self.files.disk.remove(&self.files.at(&path))?;
            self.written.remove(&path);
        }
        if self.folders.contains(folder) {
            self.files.disk.remove_folder(&self.files.at(folder))?;
            self.folders.remove(folder);
        }
        Ok(())
    }

    /// Leaves on disk all its files, and then their names.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn flush(&mut self) -> io::Result<()> {
        self.flush_waiting()?;
        let folders = self.folders.iter().collect();
        at_once(flushes_at_once(), folders, |folder: &String| {
            self.files.disk.flush_folder(&self.files.at(folder))
        })?;
        self.files.disk.flush_folder(&self.files.at(STORAGE))
    }

    /// Takes away all that it wrote, and nothing else. It gives the files that the disk does not let go.
    pub(crate) fn undo(self) -> Vec<String> {
        let Self {
            files,
            written,
            folders,
            waiting,
            last,
        } = self;
        drop(waiting);
        let mut left: Vec<String> = written.into_keys().collect();
        left.extend(last.into_iter().map(str::to_owned));
        left.retain(|path| {
            let path = files.at(path);
            files.disk.remove(&path).is_err() && !matches!(found(files.disk.look(&path)), Ok(None))
        });
        // First those that are inside others. One stays if something is left in it, and an empty one harms nobody.
        for folder in folders.iter().rev() {
            let removed = files.disk.remove_folder(&files.at(folder));
            removed.unwrap_or_default();
        }
        left
    }
}
