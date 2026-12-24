//! The room for the last acts of a full disk (STO-1.10).

use std::io::{self, ErrorKind};

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::{Room, StoreFailure, StoredPath};

use crate::disk::Thing;
use crate::files::{Files, found};
use crate::layout::RESERVE;
use crate::refusal::{is_full, strange};

/// Between two times that it is made again because something else has to be written.
const SECONDS_BETWEEN_TIMES: i64 = 10;
const SECONDS_OF_DAY: i64 = 86_400;

/// How the names of the files begin that only starting and deleting get back.
const LAST: &str = "last-";

/// How much room is kept.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReserveSize {
    /// The space.
    pub bytes: usize,
    /// How many empty files, because a disk may have no more of them and still have space.
    pub files: usize,
    /// How many files are given back only to start and to delete.
    pub last_files: usize,
    /// How many bytes each one of those has.
    pub last_bytes: usize,
}

/// Who needs to write, and so what is given back to them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Need {
    /// Nothing: it may wait.
    Common,
    /// An outcome, a stop, or another of the last acts: all but the last files.
    LastAct,
    /// Starting or deleting, without which nobody could make room: everything.
    Upkeep,
}

impl From<Room> for Need {
    fn from(room: Room) -> Self {
        match room {
            Room::Common => Self::Common,
            Room::LastActs => Self::LastAct,
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Part {
    /// For all the last acts.
    Most,
    Last,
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

    /// Makes what is missing of it. Without room for it, it stays short. It gives the paths of what is strange there, in the
    /// place of which nothing is kept.
    ///
    /// # Errors
    ///
    /// The disk refuses it for another reason.
    pub(crate) fn complete(
        &mut self,
        files: &Files,
        now: &UtcInstant,
    ) -> io::Result<Vec<StoredPath>> {
        if matches!(self.state, State::Whole) {
            return Ok(Vec::new());
        }
        self.state = State::Short {
            tried: Some(now.clone()),
        };
        let mut told = Vec::new();
        match self.make(files, &mut told) {
            Err(full) if is_full(&full) => {}
            made => {
                made?;
                self.state = State::Whole;
            }
        }
        Ok(told)
    }

    /// Writes. If there is no room, a common write is refused and nothing else changes. For the others what they need is
    /// released, and from then on nothing common is written until the reserve is whole again.
    ///
    /// # Errors
    ///
    /// Those of what is written, or there is no room for it.
    pub(crate) fn write<T>(
        &mut self,
        files: &Files,
        now: &UtcInstant,
        need: Need,
        write: impl Fn() -> io::Result<T>,
    ) -> io::Result<T> {
        let parts: &[Part] = match need {
            Need::Common if !self.admits_all(files, now)? => {
                return Err(ErrorKind::StorageFull.into());
            }
            Need::Common => &[],
            Need::LastAct => &[Part::Most],
            Need::Upkeep => &[Part::Most, Part::Last],
        };
        let mut written = write();
        for part in parts {
            if !written.as_ref().is_err_and(is_full) {
                break;
            }
            self.state = State::Short {
                tried: Some(now.clone()),
            };
            if release(files, *part)? {
                written = write();
            }
        }
        written
    }

    /// Whether it is whole, after making it again if it is time.
    fn admits_all(&mut self, files: &Files, now: &UtcInstant) -> io::Result<bool> {
        if let State::Short { tried } = &self.state
            && tried.as_ref().is_none_or(|tried| is_time(tried, now))
        {
            // What is strange was told at the start, and will be at the next one.
            self.complete(files, now)?;
        }
        Ok(matches!(self.state, State::Whole))
    }

    /// The names of its files with their lengths. The last ones go first, so that they never lack for the others.
    fn pieces(&self) -> impl Iterator<Item = (String, usize)> {
        let last = (1..=self.size.last_files).map(|number| format!("{LAST}{number}"));
        let last = last.map(|name| (name, self.size.last_bytes));
        let space = ("space".to_owned(), self.size.bytes);
        let empty = (1..=self.size.files).map(|number| (number.to_string(), 0));
        last.chain([space]).chain(empty)
    }

    /// Without room for all, what was made stays, and is released like the whole.
    fn make(&self, files: &Files, told: &mut Vec<StoredPath>) -> io::Result<()> {
        let made = files
            .has_folder(RESERVE)
            .and_then(|_| files.settle(RESERVE));
        if made.is_err() {
            return tell(RESERVE, made, told);
        }
        let known: Vec<String> = self.pieces().map(|(name, _)| name).collect();
        for name in files.names(RESERVE)? {
            if !known.contains(&name) {
                let path = format!("{RESERVE}/{name}");
                tell(&path, files.disk.remove(&files.at(&path)), told)?;
            }
        }
        for (name, length) in self.pieces() {
            let path = format!("{RESERVE}/{name}");
            tell(&path, make_piece(files, &path, length), told)?;
        }
        files.disk.flush_folder(&files.at(RESERVE))
    }
}

/// Makes a file of this length, really written, if it is not there. Its length is not enough: a copy may have left out what
/// is empty, and then it keeps nothing.
fn make_piece(files: &Files, path: &str, wanted: usize) -> io::Result<()> {
    let place = files.at(path);
    let bytes = u64::try_from(wanted).map_err(io::Error::other)?;
    match found(files.disk.look(&place))? {
        Some(Thing::File { length, allocated }) if length == bytes && allocated >= bytes => {
            return Ok(());
        }
        Some(_) => files.disk.remove(&place)?,
        None => {}
    }
    let created = files.disk.create(&place, &vec![0; wanted])?;
    if wanted > 0 {
        // Some systems take the space only then.
        files.disk.flush(created)?;
    }
    // Being there is all that an empty one has to do, and the folder is flushed after the last one.
    Ok(())
}

/// Takes away whatever there is of a part, and says whether there was something. What is strange stays, and the rest goes.
/// The folder is flushed because some systems give back the room only then.
fn release(files: &Files, part: Part) -> io::Result<bool> {
    let folder = files.at(RESERVE);
    let mut released = false;
    for name in files.names(RESERVE).unwrap_or_default() {
        let is_last = name.starts_with(LAST);
        if is_last == (part == Part::Last) {
            released |= files.disk.remove(&folder.join(name)).is_ok();
        }
    }
    if released {
        files.disk.flush_folder(&folder)?;
    }
    Ok(released)
}

/// What is strange is told, and the rest goes on.
fn tell(path: &str, made: io::Result<()>, told: &mut Vec<StoredPath>) -> io::Result<()> {
    match made.map_err(|failure| (strange(path, &failure), failure)) {
        Ok(()) => Ok(()),
        Err((Some(StoreFailure::Damaged(path)), _)) => {
            told.push(path);
            Ok(())
        }
        Err((_, failure)) => Err(failure),
    }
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
