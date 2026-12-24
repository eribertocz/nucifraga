//! One replica in a directory: whoever has the lock of the system on the file `lock` (STO-1.9).

use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;

use crate::OpenFailure;
use crate::disk::only_ours;

/// It ends when it is dropped, and with the process. The file stays.
pub(crate) struct Lock {
    _file: File,
}

impl Lock {
    /// # Errors
    ///
    /// Another one has it, or the disk refuses the file.
    pub(crate) fn take(path: &Path) -> Result<Self, OpenFailure> {
        let mut options = OpenOptions::new();
        let opened = only_ours(options.write(true).create(true).truncate(false)).open(path);
        let locked = opened.and_then(|file| Ok(file.try_lock().map(|()| file)?));
        match locked {
            Ok(file) => Ok(Self { _file: file }),
            Err(held) if held.kind() == ErrorKind::WouldBlock => Err(OpenFailure::Locked),
            Err(refused) => Err(refused.into()),
        }
    }
}
