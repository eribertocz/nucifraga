//! The room for the last acts of a full disk (STO-1.10).

use std::io::{self, ErrorKind};

use nucifraga_ports::Room;

use crate::files::{Files, STORAGE, found};
use crate::layout::RESERVE;

/// The file that keeps some space taken, to have it when there is no more.
pub(crate) struct Reserve {
    bytes: usize,
    state: State,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum State {
    Kept,
    Released,
}

impl Reserve {
    /// Makes it of this size, if it was not, or if there is space.
    ///
    /// # Errors
    ///
    /// The disk refuses it for another reason.
    pub(crate) fn open(files: &Files, bytes: usize) -> io::Result<Self> {
        let path = files.at(RESERVE);
        let length = found(files.disk.length(&path))?;
        let is_whole = length.is_some_and(|length| usize::try_from(length) == Ok(bytes));
        let mut reserve = Self {
            bytes,
            state: State::Kept,
        };
        if is_whole {
            return Ok(reserve);
        }
        if length.is_some() {
            files.disk.remove(&path)?;
        }
        reserve.state = State::Released;
        match reserve.make(files) {
            Err(full) if is_full(&full) => Ok(reserve),
            made => made.map(|()| reserve),
        }
    }

    /// Writes, and if there is no space releases the file. From then on only the last acts are written, until there is
    /// space to make it again.
    ///
    /// # Errors
    ///
    /// Those of what is written, or there is no space for it.
    pub(crate) fn write<T>(
        &mut self,
        files: &Files,
        room: Room,
        write: impl Fn() -> io::Result<T>,
    ) -> io::Result<T> {
        if self.state == State::Released && room == Room::Common {
            self.make(files)?;
        }
        match write() {
            Err(full) if is_full(&full) && self.state == State::Kept => {
                self.release(files)?;
                match room {
                    Room::Common => Err(full),
                    Room::LastActs => write(),
                }
            }
            written => written,
        }
    }

    /// Its bytes are written: a file of only a size takes no space.
    fn make(&mut self, files: &Files) -> io::Result<()> {
        files.place(STORAGE, RESERVE, &vec![0; self.bytes])?;
        self.state = State::Kept;
        Ok(())
    }

    /// The folder is flushed because some systems give back the space only then.
    fn release(&mut self, files: &Files) -> io::Result<()> {
        found(files.disk.remove(&files.at(RESERVE)))?;
        self.state = State::Released;
        files.disk.flush_folder(&files.storage)
    }
}

fn is_full(failure: &io::Error) -> bool {
    matches!(
        failure.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    )
}
