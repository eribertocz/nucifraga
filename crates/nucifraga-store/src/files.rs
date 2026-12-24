//! The files of the storage, by their path inside it. Each one comes to be whole and for ever, or not at all (STO-1.4).

use std::io::{self, ErrorKind};
use std::path::PathBuf;

use nucifraga_ports::Randomness;

use crate::Disk;

/// How the name of a file begins until it is whole. No reader looks at one of these.
pub(crate) const UNFINISHED: &str = ".tmp-";

/// The folder of the storage itself, as a path inside it.
pub(crate) const STORAGE: &str = "";

/// What became of a file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Placed {
    /// It is on disk.
    New,
    /// Nothing was written: there was already one with that name.
    Taken,
}

pub(crate) struct Files {
    pub(crate) storage: PathBuf,
    pub(crate) disk: Box<dyn Disk>,
    pub(crate) randomness: Box<dyn Randomness>,
}

impl Files {
    /// Where something is. `inside` is written with `/` on every system.
    pub(crate) fn at(&self, inside: &str) -> PathBuf {
        let names = inside.split('/').filter(|name| !name.is_empty());
        names.fold(self.storage.clone(), |path, name| path.join(name))
    }

    /// Writes a file with a name that nobody has, in a folder that is on disk.
    ///
    /// # Errors
    ///
    /// The disk refuses it. If it is because it has no space, nothing was written. Otherwise the file was not confirmed,
    /// although it may be there, and then it is whole.
    pub(crate) fn place(&self, folder: &str, name: &str, content: &[u8]) -> io::Result<Placed> {
        let folder = self.at(folder);
        let unfinished = folder.join(self.unfinished_name()?);
        let written = self.disk.create(&unfinished, content);
        let written = written.and_then(|file| self.disk.flush(file));
        let linked = written.map(|()| self.disk.link(&unfinished, &folder.join(name)));
        // Also after a failure, of which the reason goes first: what is left is deleted at the next start.
        let removed = self.disk.remove(&unfinished);
        match linked? {
            Err(taken) if taken.kind() == ErrorKind::AlreadyExists => {
                removed.map(|()| Placed::Taken)
            }
            Err(failure) => Err(failure),
            Ok(()) => {
                let flushed = removed.and_then(|()| self.disk.flush_folder(&folder));
                // It is there, so it is never written again, not even with more space.
                flushed.map_err(io::Error::other).map(|()| Placed::New)
            }
        }
    }

    /// Makes what is missing of a folder, and leaves on disk all its names and those that lead to it. A process that was
    /// killed may have left names that everybody sees and that a cut of the power would take.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn settle(&self, folder: &str) -> io::Result<()> {
        let mut path = self.storage.clone();
        for name in folder.split('/') {
            let above = path.clone();
            path.push(name);
            match self.disk.make_folder(&path) {
                Err(made) if made.kind() == ErrorKind::AlreadyExists => {}
                made => made?,
            }
            self.disk.flush_folder(&above)?;
        }
        self.disk.flush_folder(&path)
    }

    /// What a folder holds. One that does not exist holds nothing.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn names(&self, folder: &str) -> io::Result<Vec<String>> {
        Ok(found(self.disk.names(&self.at(folder)))?.unwrap_or_default())
    }

    /// Whether there is a file or a folder with this path.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn has(&self, inside: &str) -> io::Result<bool> {
        Ok(found(self.disk.length(&self.at(inside)))?.is_some())
    }

    /// Takes away a folder that is empty, if it is there, and leaves it so on disk. It may have been taken away before by a
    /// process that was killed, and then a cut of the power would bring it back.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn remove_folder(&self, folder: &str) -> io::Result<()> {
        let path = self.at(folder);
        found(self.disk.remove_folder(&path))?;
        let above = path.parent().unwrap_or(&self.storage);
        found(self.disk.flush_folder(above)).map(drop)
    }

    /// Shows whether the disk gives a second name to a file, without which nothing is placed.
    ///
    /// # Errors
    ///
    /// It does not, or it refuses to write.
    pub(crate) fn try_links(&self) -> io::Result<()> {
        let [one, other] = [self.unfinished_name()?, self.unfinished_name()?];
        let [one, other] = [self.at(&one), self.at(&other)];
        self.disk.flush(self.disk.create(&one, b"")?)?;
        self.disk.link(&one, &other)?;
        self.disk.remove(&one)?;
        self.disk.remove(&other)
    }

    fn unfinished_name(&self) -> io::Result<String> {
        let mut random = [0; 16];
        let filled = self.randomness.fill(&mut random);
        filled.map_err(|_| io::Error::other("the system gives no random bytes"))?;
        let digits: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(format!("{UNFINISHED}{digits}"))
    }
}

/// Nothing, if what was looked for does not exist.
pub(crate) fn found<T>(answer: io::Result<T>) -> io::Result<Option<T>> {
    match answer {
        Ok(found) => Ok(Some(found)),
        Err(missing) if missing.kind() == ErrorKind::NotFound => Ok(None),
        Err(failure) => Err(failure),
    }
}
