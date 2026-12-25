//! A copy while it is written, in a folder that may be on a disk of any kind: no file has two names in it (STO-4.1).

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};

use nucifraga_contracts::{Hash, Whole};

use crate::files::{Files, STORAGE, found};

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
            last: Vec::new(),
        }
    }

    /// Every file that it has, by its path.
    pub(crate) fn written(&self) -> &BTreeMap<String, Written> {
        &self.written
    }

    /// Writes a file and flushes it. Its folder is flushed at the end.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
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
        self.files.disk.flush(created?)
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

    /// Leaves on disk the names of all its files.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn flush(&self) -> io::Result<()> {
        for folder in &self.folders {
            self.files.disk.flush_folder(&self.files.at(folder))?;
        }
        self.files.disk.flush_folder(&self.files.at(STORAGE))
    }

    /// Takes away all that it wrote, and nothing else: all that it can, before telling what it could not.
    ///
    /// # Errors
    ///
    /// The disk refuses to take away something.
    pub(crate) fn undo(self) -> io::Result<()> {
        let Self {
            files,
            written,
            folders,
            last,
        } = self;
        let mut removed = Ok(());
        for path in written
            .into_keys()
            .chain(last.into_iter().map(str::to_owned))
        {
            // One may not have come to be there.
            let path = files.at(&path);
            removed = removed.and(match found(files.disk.look(&path)) {
                Ok(None) => Ok(()),
                _ => files.disk.remove(&path),
            });
        }
        // First those that are inside others.
        for folder in folders.iter().rev() {
            removed = removed.and(files.disk.remove_folder(&files.at(folder)));
        }
        removed
    }
}
