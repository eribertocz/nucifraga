//! One replica in a directory: whoever has the lock of the system on the file `lock` (STO-1.9).

use std::fs::{File, OpenOptions};
use std::io::ErrorKind;

use crate::OpenFailure;
use crate::disk::{Thing, only_ours};
use crate::files::{Files, found};
use crate::layout::{LOCK, damaged};

/// It ends when it is dropped, and with the process. The file stays.
pub(crate) struct Lock {
    pub(crate) file: File,
}

impl Drop for Lock {
    /// Closing the file is not enough: a process that this one has just started may still have it.
    fn drop(&mut self) {
        // If the system refuses it, it ends when nobody has the file.
        self.file.unlock().unwrap_or_default();
    }
}

impl Lock {
    /// Whether what has its name is no longer the file that this process holds, because it was deleted or another folder is in the
    /// place of its own: somebody else may hold another one. A system that does not say it now does not say that it was lost.
    pub(crate) fn is_lost(&self, files: &Files) -> bool {
        match found(std::fs::symlink_metadata(files.at(LOCK))) {
            Ok(Some(there)) => {
                let held = self.file.metadata();
                held.is_ok_and(|held| !system::is_same(&there, &held))
            }
            missing => missing.is_ok(),
        }
    }

    /// # Errors
    ///
    /// Another one has it, or the disk refuses the file.
    pub(crate) fn take(files: &Files) -> Result<Self, OpenFailure> {
        let path = files.at(LOCK);
        // A pipe would be waited for.
        if !matches!(
            found(files.disk.look(&path))?,
            None | Some(Thing::File { .. })
        ) {
            return Err(damaged(LOCK).into());
        }
        let mut options = OpenOptions::new();
        let opened = only_ours(options.write(true).create(true).truncate(false));
        let opened = system::kept(opened).open(path);
        let locked = opened.and_then(|file| Ok(file.try_lock().map(|()| file)?));
        match locked {
            Ok(file) => Ok(Self { file }),
            Err(held) if held.kind() == ErrorKind::WouldBlock => Err(OpenFailure::Locked),
            Err(refused) => Err(refused.into()),
        }
    }
}

#[cfg(unix)]
mod system {
    use std::fs::{Metadata, OpenOptions};
    use std::os::unix::fs::MetadataExt;

    /// Whoever may write in the folder may take the name away.
    pub(super) fn kept(options: &mut OpenOptions) -> &mut OpenOptions {
        options
    }

    pub(super) fn is_same(one: &Metadata, other: &Metadata) -> bool {
        (one.dev(), one.ino()) == (other.dev(), other.ino())
    }
}

#[cfg(windows)]
mod system {
    use std::fs::{Metadata, OpenOptions};
    use std::os::windows::fs::OpenOptionsExt;

    /// `FILE_SHARE_READ` and `FILE_SHARE_WRITE`, without `FILE_SHARE_DELETE`.
    const NOT_TO_DELETE: u32 = 0x3;

    /// While it is open nobody deletes it, moves it or moves its folder.
    pub(super) fn kept(options: &mut OpenOptions) -> &mut OpenOptions {
        options.share_mode(NOT_TO_DELETE)
    }

    /// So what has its name is always the same file.
    pub(super) fn is_same(_: &Metadata, _: &Metadata) -> bool {
        true
    }
}
