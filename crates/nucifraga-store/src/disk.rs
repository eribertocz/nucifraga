//! What the storage asks of the disk, one call at a time, so that a test can cut the power after any of them.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, Metadata, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub(crate) use system::only_ours;

/// The calls to a disk. What one of them wrote is there after a cut of the power only once it was flushed.
pub trait Disk: Send + Sync {
    /// Makes a file that did not exist and writes it whole, without flushing it.
    ///
    /// # Errors
    ///
    /// The system refuses it. Part of the file may be there.
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created>;

    /// Flushes what a file holds. It is the same file that was written, because the system tells a failure of writing
    /// only to whoever had it open.
    ///
    /// # Errors
    ///
    /// The system refuses it, and the file is not to be trusted.
    fn flush(&self, file: Created) -> io::Result<()>;

    /// Flushes a file that somebody else wrote.
    ///
    /// # Errors
    ///
    /// The system refuses it.
    fn flush_file(&self, path: &Path) -> io::Result<()>;

    /// Gives a file another name, if that name is free.
    ///
    /// # Errors
    ///
    /// The system refuses it: with `AlreadyExists`, the name is taken.
    fn link(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Gives a file the name of another one, which it replaces whole if it is there.
    ///
    /// # Errors
    ///
    /// The system refuses it, and the other one stays.
    fn replace(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Takes a file or a whole folder to another place, where there is nothing. After a cut it is in one of the two.
    ///
    /// # Errors
    ///
    /// The system refuses it, and it stays where it was.
    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()>;

    /// Takes away the name of a file.
    ///
    /// # Errors
    ///
    /// The system refuses it.
    fn remove(&self, path: &Path) -> io::Result<()>;

    /// Makes a folder in one that exists.
    ///
    /// # Errors
    ///
    /// The system refuses it: with `AlreadyExists`, the name is taken.
    fn make_folder(&self, path: &Path) -> io::Result<()>;

    /// Takes away a folder that is empty.
    ///
    /// # Errors
    ///
    /// The system refuses it.
    fn remove_folder(&self, path: &Path) -> io::Result<()>;

    /// Flushes the names that a folder holds.
    ///
    /// # Errors
    ///
    /// The system refuses it.
    fn flush_folder(&self, path: &Path) -> io::Result<()>;

    /// What a folder holds, in the order of the names. One that is not text is of nobody here, and is not given.
    ///
    /// # Errors
    ///
    /// The system refuses it: with `NotFound`, there is no such folder.
    fn names(&self, path: &Path) -> io::Result<Vec<String>>;

    /// What a file holds.
    ///
    /// # Errors
    ///
    /// The system refuses it: with `NotFound`, there is no such file.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;

    /// Where a link leads, as it says it. Nothing, if this is not a link.
    ///
    /// # Errors
    ///
    /// The system refuses it: with `NotFound`, nothing has this name.
    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>>;

    /// What has this name, without following it if it is a link.
    ///
    /// # Errors
    ///
    /// The system refuses it: with `NotFound`, nothing has it.
    fn look(&self, path: &Path) -> io::Result<Thing>;
}

/// What a name of the disk is of.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Thing {
    /// A file.
    File {
        /// How many bytes it has.
        length: u64,
        /// How many the disk keeps for it: fewer, if some were never written.
        allocated: u64,
    },
    /// A folder.
    Folder,
    /// A link, a pipe, a device: nothing that the storage makes.
    Strange,
}

/// A file just written, which nobody has flushed.
#[must_use]
#[derive(Debug)]
pub struct Created {
    path: PathBuf,
    file: File,
}

impl Created {
    /// Where it is.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The disk of the computer.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemDisk;

impl Disk for SystemDisk {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        let mut file = only_ours(OpenOptions::new().write(true).create_new(true)).open(path)?;
        file.write_all(content)?;
        let path = path.to_owned();
        Ok(Created { path, file })
    }

    /// On macOS the library of Rust asks for `F_FULLFSYNC`: `fsync` alone does not empty the memory of the disk.
    fn flush(&self, file: Created) -> io::Result<()> {
        file.file.sync_all()
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        system::open_to_flush(path)?.sync_all()
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::hard_link(from, to)
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        system::folder_only_ours().create(path)
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        fs::remove_dir(path)
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        system::open_to_flush(path)?.sync_all()
    }

    fn names(&self, path: &Path) -> io::Result<Vec<String>> {
        let entries = fs::read_dir(path)?.map(|entry| entry.map(|entry| entry.file_name()));
        let names: Vec<OsString> = entries.collect::<io::Result<_>>()?;
        let names = names.into_iter().filter_map(|name| name.into_string().ok());
        Ok(BTreeSet::from_iter(names).into_iter().collect())
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        fs::read(path)
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        let is_link = fs::symlink_metadata(path)?.is_symlink();
        is_link.then(|| fs::read_link(path)).transpose()
    }

    fn look(&self, path: &Path) -> io::Result<Thing> {
        let found = fs::symlink_metadata(path)?;
        Ok(if found.is_dir() {
            Thing::Folder
        } else if found.is_file() {
            Thing::File {
                length: found.len(),
                allocated: system::allocated(&found),
            }
        } else {
            Thing::Strange
        })
    }
}

#[cfg(unix)]
mod system {
    use super::{DirBuilder, File, Metadata, OpenOptions, Path, io};
    use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};

    /// In which the system counts, whatever the size of its blocks is.
    const BYTES_OF_BLOCK: u64 = 512;

    pub(super) fn allocated(found: &Metadata) -> u64 {
        found.blocks().saturating_mul(BYTES_OF_BLOCK)
    }

    pub(crate) fn only_ours(options: &mut OpenOptions) -> &mut OpenOptions {
        options.mode(0o600)
    }

    pub(super) fn folder_only_ours() -> DirBuilder {
        let mut builder = DirBuilder::new();
        builder.mode(0o700);
        builder
    }

    pub(super) fn open_to_flush(path: &Path) -> io::Result<File> {
        File::open(path)
    }
}

/// Files and folders take the permissions of the folder above.
#[cfg(windows)]
mod system {
    use super::{DirBuilder, File, Metadata, OpenOptions, Path, io};
    use std::os::windows::fs::OpenOptionsExt;

    /// `FILE_FLAG_BACKUP_SEMANTICS`: without it, Windows opens no folder.
    const FOLDERS_TOO: u32 = 0x0200_0000;

    /// A file has holes only if whoever writes it asks for them, and here nobody does.
    pub(super) fn allocated(found: &Metadata) -> u64 {
        found.len()
    }

    pub(crate) fn only_ours(options: &mut OpenOptions) -> &mut OpenOptions {
        options
    }

    pub(super) fn folder_only_ours() -> DirBuilder {
        DirBuilder::new()
    }

    /// To write, because Windows flushes only for whoever may do it.
    pub(super) fn open_to_flush(path: &Path) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.write(true).custom_flags(FOLDERS_TOO).open(path)
    }
}
