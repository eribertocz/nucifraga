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
        let opened = only_ours(options.write(true).create(true).truncate(false)).open(path);
        let locked = opened.and_then(|file| Ok(file.try_lock().map(|()| file)?));
        match locked {
            Ok(file) => Ok(Self { file }),
            Err(held) if held.kind() == ErrorKind::WouldBlock => Err(OpenFailure::Locked),
            Err(refused) => Err(refused.into()),
        }
    }
}
