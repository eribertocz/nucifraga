//! The room for the last acts of a full disk (STO-1.10).

use std::io::{self, ErrorKind};

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::Room;

use crate::disk::Thing;
use crate::files::{Files, found};
use crate::layout::RESERVE;

/// Between two times that it is made again because something else has to be written.
const SECONDS_BETWEEN_TIMES: i64 = 10;
const SECONDS_OF_DAY: i64 = 86_400;

/// The file with the space. The others are empty and are named by their number.
const SPACE: &str = "space";

/// How much room is kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReserveSize {
    /// The space.
    pub bytes: usize,
    /// How many files, because a disk may have no more of them and still have space.
    pub files: usize,
}

/// The folder that keeps some room taken, to have it when there is no more.
pub(crate) struct Reserve {
    size: ReserveSize,
    state: State,
}

enum State {
    Whole,
    /// Some of it is missing, and only the last acts are written.
    Short {
        /// When it was last tried to make it.
        tried: Option<UtcInstant>,
    },
}

impl Reserve {
    /// One that nobody has looked at yet. What there is of it may already be released.
    pub(crate) fn new(size: ReserveSize) -> Self {
        let state = State::Short { tried: None };
        Self { size, state }
    }

    /// Makes it if it is not whole. Without room for it, it stays short.
    ///
    /// # Errors
    ///
    /// The disk refuses it for another reason.
    pub(crate) fn complete(&mut self, files: &Files, now: &UtcInstant) -> io::Result<()> {
        if matches!(self.state, State::Whole) {
            return Ok(());
        }
        if self.is_whole(files)? {
            self.state = State::Whole;
            return Ok(());
        }
        self.state = State::Short {
            tried: Some(now.clone()),
        };
        match self.make(files) {
            Err(full) if is_full(&full) => Ok(()),
            made => made.map(|()| self.state = State::Whole),
        }
    }

    /// Writes. If there is no room, it releases all that it keeps, and from then on only the last acts are written, until
    /// it is whole again.
    ///
    /// # Errors
    ///
    /// Those of what is written, or there is no room for it.
    pub(crate) fn write<T>(
        &mut self,
        files: &Files,
        now: &UtcInstant,
        room: Room,
        write: impl Fn() -> io::Result<T>,
    ) -> io::Result<T> {
        if room == Room::Common && !self.admits_all(files, now)? {
            return Err(ErrorKind::StorageFull.into());
        }
        match write() {
            Err(full) if is_full(&full) => {
                self.state = State::Short {
                    tried: Some(now.clone()),
                };
                let released = release(files)?;
                match room {
                    Room::LastActs if released => write(),
                    _ => Err(full),
                }
            }
            written => written,
        }
    }

    /// Whether it is whole, after making it again if it is time.
    fn admits_all(&mut self, files: &Files, now: &UtcInstant) -> io::Result<bool> {
        if let State::Short { tried } = &self.state
            && tried.as_ref().is_none_or(|tried| is_time(tried, now))
        {
            self.complete(files, now)?;
        }
        Ok(matches!(self.state, State::Whole))
    }

    /// Its size is not enough: a copy may have left out what is empty, and then it keeps nothing.
    fn is_whole(&self, files: &Files) -> io::Result<bool> {
        let names = files.names(RESERVE)?;
        let space = found(files.disk.look(&files.at(RESERVE).join(SPACE)))?;
        let bytes = u64::try_from(self.size.bytes).map_err(io::Error::other)?;
        let has_space = matches!(space, Some(Thing::File { length, allocated })
            if length == bytes && allocated >= bytes);
        Ok(has_space && names.len() == self.size.files.saturating_add(1))
    }

    /// Without room for all, what was made stays, and is released like the whole.
    fn make(&self, files: &Files) -> io::Result<()> {
        files.settle(RESERVE)?;
        release(files)?;
        let folder = files.at(RESERVE);
        let space = files
            .disk
            .create(&folder.join(SPACE), &vec![0; self.size.bytes])?;
        files.disk.flush(space)?;
        for number in 1..=self.size.files {
            // Being there is all that it has to do, and the folder is flushed after the last one.
            files
                .disk
                .create(&folder.join(number.to_string()), b"")
                .map(drop)?;
        }
        files.disk.flush_folder(&folder)
    }
}

/// Takes away whatever there is, and says whether there was something. The folder is flushed because some systems give back
/// the room only then.
fn release(files: &Files) -> io::Result<bool> {
    let names = files.names(RESERVE)?;
    let folder = files.at(RESERVE);
    for name in &names {
        files.disk.remove(&folder.join(name))?;
    }
    if !names.is_empty() {
        files.disk.flush_folder(&folder)?;
    }
    Ok(!names.is_empty())
}

fn is_full(failure: &io::Error) -> bool {
    matches!(
        failure.kind(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded
    )
}

/// Of the day only its seconds are looked at. A clock that goes back, or another day, only makes it be tried before.
fn is_time(tried: &UtcInstant, now: &UtcInstant) -> bool {
    let passed = second_of_day(now).saturating_sub(second_of_day(tried));
    passed.rem_euclid(SECONDS_OF_DAY) >= SECONDS_BETWEEN_TIMES
}

/// Of `YYYY-MM-DDTHH:MM:SS.mmmZ`.
fn second_of_day(instant: &UtcInstant) -> i64 {
    let time = instant.as_str().get(11..19).unwrap_or_default();
    let parts = time.split(':').filter_map(|part| part.parse::<i64>().ok());
    parts.fold(0, |total, part| {
        total.saturating_mul(60).saturating_add(part)
    })
}
