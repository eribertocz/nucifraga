//! The locks of the system: on the file `lock`, one replica in a directory (STO-1.9); on `copying`, whoever makes a backup and
//! whoever changes what it would copy (STO-4.1).

use std::fs::{File, OpenOptions, TryLockError};
use std::io::ErrorKind;

use crate::OpenFailure;
use crate::disk::{Thing, only_ours};
use crate::files::{Files, found};
use crate::layout::LOCK;
use crate::refusal::{Refused, at};

/// Why there is no lock.
#[derive(Debug)]
pub(crate) enum Unlocked {
    /// Another one has it.
    Held,
    /// The disk refuses its file, or something else is in its place.
    Refused(Refused),
}

impl From<Unlocked> for OpenFailure {
    fn from(unlocked: Unlocked) -> Self {
        match unlocked {
            Unlocked::Held => Self::Locked,
            Unlocked::Refused(refused) => refused.told().into(),
        }
    }
}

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

    /// The one of the file with this name, for nobody else.
    ///
    /// # Errors
    ///
    /// Another one has it, or the disk refuses the file.
    pub(crate) fn take(files: &Files, name: &str) -> Result<Self, Unlocked> {
        Self::of(files, name, File::try_lock)
    }

    /// The same, with whoever else shares it.
    ///
    /// # Errors
    ///
    /// Somebody has it alone, or the disk refuses the file.
    pub(crate) fn share(files: &Files, name: &str) -> Result<Self, Unlocked> {
        Self::of(files, name, File::try_lock_shared)
    }

    fn of(
        files: &Files,
        name: &str,
        lock: fn(&File) -> Result<(), TryLockError>,
    ) -> Result<Self, Unlocked> {
        let path = files.at(name);
        let refused = |failure| Unlocked::Refused(at(name)(failure));
        // A pipe would be waited for.
        if !matches!(
            found(files.disk.look(&path)).map_err(refused)?,
            None | Some(Thing::File { .. })
        ) {
            return Err(refused(ErrorKind::IsADirectory.into()));
        }
        let mut options = OpenOptions::new();
        let opened = only_ours(options.write(true).create(true).truncate(false));
        let opened = system::kept(opened).open(path);
        let locked = opened.and_then(|file| Ok(lock(&file).map(|()| file)?));
        match locked {
            Ok(file) => Ok(Self { file }),
            Err(held) if held.kind() == ErrorKind::WouldBlock => Err(Unlocked::Held),
            Err(failure) => Err(refused(failure)),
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
