//! The files of the storage, by their path inside it. Each one comes to be whole and for ever, or not at all (STO-1.4).

use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nucifraga_ports::{NoRandomness, Randomness};

use crate::Disk;
use crate::disk::Thing;
use crate::refusal::{Refused, at};
use crate::shown_path::shown_name;

/// How the name of a file begins until it is whole. No reader looks at one of these.
pub(crate) const UNFINISHED: &str = ".tmp-";

/// The folder of the storage itself, as a path inside it.
pub(crate) const STORAGE: &str = "";

/// What a trial writes: something, because an empty file is made also where there is no space.
const TRIAL: &[u8] = b"nucifraga\n";

/// What became of a file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Placed {
    /// It is on disk.
    New,
    /// Nothing was written: there was already one with that name.
    Taken,
}

/// The folder of the storage may be a link. Inside it none is followed.
#[derive(Clone)]
pub(crate) struct Files {
    pub(crate) storage: PathBuf,
    /// What the first level always has. If it is gone, so is the storage, and that something is not there says nothing.
    pub(crate) sign: &'static str,
    pub(crate) disk: Arc<dyn Disk>,
    pub(crate) randomness: Arc<dyn Randomness>,
}

impl Files {
    /// Where something is. `inside` is written with `/` on every system.
    pub(crate) fn at(&self, inside: &str) -> PathBuf {
        let names = inside.split('/').filter(|name| !name.is_empty());
        names.fold(self.storage.clone(), |path, name| path.join(name))
    }

    /// Those of another folder of the same disk.
    pub(crate) fn elsewhere(&self, storage: PathBuf, sign: &'static str) -> Self {
        Self {
            storage,
            sign,
            ..self.clone()
        }
    }

    /// Whether the storage is still in its place.
    ///
    /// # Errors
    ///
    /// It is not, or the disk does not answer.
    pub(crate) fn is_there(&self) -> io::Result<()> {
        self.disk.look(&self.storage.join(self.sign)).map(drop)
    }

    /// Whether a folder exists.
    ///
    /// # Errors
    ///
    /// The disk refuses it: with `NotADirectory`, it or one that leads to it is something else; with `NotFound`, the storage
    /// is gone.
    pub(crate) fn has_folder(&self, folder: &str) -> io::Result<bool> {
        let mut path = self.storage.clone();
        for name in folder.split('/').filter(|name| !name.is_empty()) {
            path.push(name);
            match found(self.disk.look(&path))? {
                Some(Thing::Folder) => {}
                Some(_) => return Err(ErrorKind::NotADirectory.into()),
                None => return self.is_there().map(|()| false),
            }
        }
        Ok(true)
    }

    /// What a folder holds, as it is shown. No name of the storage is like that of something that is not text.
    ///
    /// # Errors
    ///
    /// Those of `has_folder`.
    pub(crate) fn names(&self, folder: &str) -> io::Result<Vec<String>> {
        let names = self.true_names(folder)?;
        Ok(names.iter().map(|name| shown_name(name)).collect())
    }

    /// What a folder holds, with the names that lead to it. One that does not exist holds nothing, also if somebody takes it
    /// away meanwhile.
    ///
    /// # Errors
    ///
    /// Those of `has_folder`.
    pub(crate) fn true_names(&self, folder: &str) -> io::Result<Vec<OsString>> {
        if self.has_folder(folder)? {
            match found(self.disk.names(&self.at(folder)))? {
                Some(names) => Ok(names),
                None => self.is_there().map(|()| Vec::new()),
            }
        } else {
            Ok(Vec::new())
        }
    }

    /// What a file holds, if it exists until it is read.
    ///
    /// # Errors
    ///
    /// The disk refuses it, or it is something else, which is not opened because it may never answer; with
    /// `FileTooLarge`, it has more than `most` bytes, and it is not read.
    pub(crate) fn read(
        &self,
        folder: &str,
        name: &str,
        most: usize,
    ) -> io::Result<Option<Vec<u8>>> {
        if !self.has_folder(folder)? {
            return Ok(None);
        }
        let path = self.at(folder).join(name);
        match found(self.disk.look(&path))? {
            None => Ok(None),
            Some(Thing::File { length, .. })
                if usize::try_from(length).is_ok_and(|it| it <= most) =>
            {
                match found(self.disk.read(&path))? {
                    None => self.is_there().map(|()| None),
                    read => Ok(read),
                }
            }
            Some(Thing::File { .. }) => Err(ErrorKind::FileTooLarge.into()),
            Some(Thing::Folder | Thing::Strange) => Err(ErrorKind::IsADirectory.into()),
        }
    }

    /// Writes a file with a name that nobody has, in a folder that is on disk.
    ///
    /// # Errors
    ///
    /// The disk refuses it. If it is because it has no space, nothing was written. Otherwise the file was not confirmed,
    /// although it may be there, and then it is whole.
    pub(crate) fn place(&self, folder: &str, name: &str, content: &[u8]) -> io::Result<Placed> {
        if !self.has_folder(folder)? {
            return Err(ErrorKind::NotFound.into());
        }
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

    /// Writes a file in a folder that is on disk, also if there was already one with that name. It is always one of the two,
    /// whole.
    ///
    /// # Errors
    ///
    /// The disk refuses it. The new one was not confirmed, although it may be there.
    pub(crate) fn replace(&self, folder: &str, name: &str, content: &[u8]) -> io::Result<()> {
        self.exchange(folder, name, content)?;
        self.disk.flush_folder(&self.at(folder))
    }

    /// The same, but nobody has flushed yet the folder where it has its name.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn exchange(&self, folder: &str, name: &str, content: &[u8]) -> io::Result<()> {
        if !self.has_folder(folder)? {
            return Err(ErrorKind::NotFound.into());
        }
        let folder = self.at(folder);
        let unfinished = folder.join(self.unfinished_name()?);
        let written = self.disk.create(&unfinished, content);
        let written = written.and_then(|file| self.disk.flush(file));
        let place = folder.join(name);
        let replaced = written.and_then(|()| {
            let replaced = self.disk.replace(&unfinished, &place);
            self.or_folder(&place, replaced)
        });
        if replaced.is_err() {
            // The reason goes first: what is left is deleted at the next start.
            self.disk.remove(&unfinished).unwrap_or_default();
        }
        replaced
    }

    /// Makes what is missing of a folder, and leaves on disk all its names and those that lead to it. A process that was
    /// killed, or a call that failed, may have left names that everybody sees and that a cut of the power would take. Whoever
    /// calls has looked with `has_folder` at what there is.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn settle(&self, folder: &str) -> io::Result<()> {
        let mut path = self.storage.clone();
        for name in folder.split('/') {
            let above = path.clone();
            path.push(name);
            if found(self.disk.look(&path))?.is_none() {
                self.disk.make_folder(&path)?;
            }
            self.disk.flush_folder(&above)?;
        }
        self.disk.flush_folder(&path)
    }

    /// Leaves on disk that a folder does not exist: another one that was there may only seem to have gone.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn settle_missing(&self, folder: &str) -> io::Result<()> {
        let path = self.at(folder);
        for above in path.ancestors().skip(1) {
            if found(self.disk.flush_folder(above))?.is_some() {
                break;
            }
        }
        Ok(())
    }

    /// Leaves on disk the names of the first level.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn flush_storage(&self) -> Result<(), Refused> {
        self.disk.flush_folder(&self.storage).map_err(at(STORAGE))
    }

    /// Takes away the name of a file.
    ///
    /// # Errors
    ///
    /// The disk refuses it: with `IsADirectory`, it is a folder. Some systems say only that it may not be touched.
    pub(crate) fn remove(&self, path: &Path) -> io::Result<()> {
        self.or_folder(path, self.disk.remove(path))
    }

    /// What the disk answered of a file. If it refused it because it is a folder, it says so on every system.
    fn or_folder(&self, path: &Path, answer: io::Result<()>) -> io::Result<()> {
        if answer.is_err() && matches!(self.disk.look(path), Ok(Thing::Folder)) {
            return Err(ErrorKind::IsADirectory.into());
        }
        answer
    }

    /// Takes away a folder that is empty, if it is there, and leaves it so on disk.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn remove_folder(&self, folder: &str) -> io::Result<()> {
        found(self.disk.remove_folder(&self.at(folder)))?;
        self.settle_missing(folder)
    }

    /// Shows whether the disk gives a second name to a file, without which nothing is placed. It leaves nothing behind.
    ///
    /// # Errors
    ///
    /// It refuses to write; with `Unsupported`, it writes and does not give it.
    pub(crate) fn try_links(&self) -> io::Result<()> {
        let [one, other] = [self.unfinished_name()?, self.unfinished_name()?];
        let [one, other] = [self.at(&one), self.at(&other)];
        let created = self.disk.create(&one, b"");
        let linked = created
            .and_then(|file| self.disk.flush(file))
            .and_then(|()| self.disk.link(&one, &other).map_err(without_links));
        let removed = [&one, &other].map(|path| found(self.disk.remove(path)));
        linked?;
        removed.into_iter().try_for_each(|one| one.map(drop))
    }

    /// Writes, flushes and deletes a file, to know whether the storage can be written now.
    ///
    /// # Errors
    ///
    /// It cannot, or it is no longer there.
    pub(crate) fn try_writing(&self) -> io::Result<()> {
        self.is_there()?;
        let path = self.at(&self.unfinished_name()?);
        let created = self.disk.create(&path, TRIAL);
        let flushed = created.and_then(|file| self.disk.flush(file));
        let removed = found(self.disk.remove(&path));
        flushed?;
        removed.map(drop)
    }

    pub(crate) fn unfinished_name(&self) -> io::Result<String> {
        let name = random_name(&*self.randomness);
        let name = name.map_err(|_| io::Error::other("the system gives no random bytes"))?;
        Ok(format!("{UNFINISHED}{name}"))
    }
}

/// A name that nobody else has, of 32 hexadecimal digits.
///
/// # Errors
///
/// The system gives no random bytes.
pub fn random_name(randomness: &dyn Randomness) -> Result<String, NoRandomness> {
    let mut random = [0; 16];
    randomness.fill(&mut random)?;
    Ok(random.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Of whoever has just written in a folder, a refusal to link there is of its file system. Linux and Windows say it in other
/// ways than `Unsupported`.
fn without_links(refused: io::Error) -> io::Error {
    /// `ERROR_INVALID_FUNCTION`.
    const NOT_A_FUNCTION: i32 = 1;
    let is_windows = cfg!(windows) && refused.raw_os_error() == Some(NOT_A_FUNCTION);
    if is_windows || refused.kind() == ErrorKind::PermissionDenied {
        ErrorKind::Unsupported.into()
    } else {
        refused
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
