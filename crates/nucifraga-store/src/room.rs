//! The room for the last acts of a full disk (STO-1.10).

use std::io::{self, ErrorKind};

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::{Room, StoreFailure};

use crate::disk::Thing;
use crate::files::{Files, UNFINISHED, found};
use crate::layout::RESERVE;
use crate::refusal::{Refused, at};
use crate::shown_path::shown_name;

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

/// The folder that keeps some room taken, to have it when there is no more.
pub(crate) struct Reserve {
    size: ReserveSize,
    state: State,
}

enum State {
    Whole,
    /// Some of it is missing.
    Short {
        /// Whether it is for lack of room, or because it was given back. Then only the last acts are written.
        is_needed: bool,
        /// When it was last tried to make it.
        tried: Option<UtcInstant>,
    },
}

impl Reserve {
    /// One that nobody has looked at yet. What there is of it may already be released.
    pub(crate) fn new(size: ReserveSize) -> Self {
        let state = State::Short {
            is_needed: true,
            tried: None,
        };
        Self { size, state }
    }

    /// Makes what is missing of it. Without room for it, it stays short. It gives what is strange there, in the place of
    /// which nothing is kept, and what the disk refuses, which is tried again later.
    pub(crate) fn complete(&mut self, files: &Files, now: &UtcInstant) -> Vec<StoreFailure> {
        let mut told = Vec::new();
        let made = self.make(files, &mut told);
        let is_refused = told
            .iter()
            .any(|told| matches!(told, StoreFailure::Refused(_)));
        self.state = match made {
            Ok(()) if !is_refused => State::Whole,
            made => State::Short {
                is_needed: made.is_err(),
                tried: Some(now.clone()),
            },
        };
        told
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
        write: impl Fn() -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        if need == Need::Common && !self.admits_all(files, now) {
            return Err(at(RESERVE)(ErrorKind::StorageFull.into()));
        }
        let mut written = write();
        let is_full = |written: &Result<T, Refused>| written.as_ref().is_err_and(Refused::is_full);
        if need != Need::Common && is_full(&written) {
            self.state = State::Short {
                is_needed: true,
                tried: Some(now.clone()),
            };
            if release(files, |name| !name.starts_with(LAST)) {
                written = write();
            }
        }
        if need == Need::Upkeep && !matches!(self.state, State::Whole) {
            // Only as many as it needs.
            for number in 1..=self.size.last_files {
                if is_full(&written) && release(files, |name| name == format!("{LAST}{number}")) {
                    written = write();
                }
            }
            self.make_last(files);
        }
        written
    }
    /// The names of its files with their lengths. The last ones go first, so that they never lack for the others.
    fn pieces(&self) -> impl Iterator<Item = (String, usize)> {
        let last = (1..=self.size.last_files).map(|number| format!("{LAST}{number}"));
        let last = last.map(|name| (name, self.size.last_bytes));
        let space = ("space".to_owned(), self.size.bytes);
        let empty = (1..=self.size.files).map(|number| (number.to_string(), 0));
        last.chain([space]).chain(empty)
    }

    /// Whether it is whole, after making it again if it is time.
    fn admits_all(&mut self, files: &Files, now: &UtcInstant) -> bool {
        if let State::Short { tried, .. } = &self.state
            && tried.as_ref().is_none_or(|tried| is_time(tried, now))
        {
            // What there is there that is strange or refused was told at the start, and will be at the next one.
            self.complete(files, now);
        }
        !matches!(
            self.state,
            State::Short {
                is_needed: true,
                ..
            }
        )
    }

    /// Without room for all, what was made stays, and is released like the whole. The folder is flushed also if nothing was
    /// missing: a process that was killed may have left names that are not on disk.
    fn make(&self, files: &Files, told: &mut Vec<StoreFailure>) -> Result<(), Refused> {
        let folder = files
            .has_folder(RESERVE)
            .and_then(|_| files.settle(RESERVE));
        if folder.is_err() {
            return tell(folder.map_err(at(RESERVE)), told);
        }
        let known: Vec<String> = self.pieces().map(|(name, _)| name).collect();
        let names = files.true_names(RESERVE).map_err(at(RESERVE));
        for name in names.iter().flatten() {
            let shown = shown_name(name);
            if !known.contains(&shown) {
                let path = format!("{RESERVE}/{shown}");
                let removed = files.remove(&files.at(RESERVE).join(name));
                tell(removed.map_err(at(&path)), told)?;
            }
        }
        tell(names.map(drop), told)?;
        for (name, length) in self.pieces() {
            let path = format!("{RESERVE}/{name}");
            tell(make_piece(files, &name, length).map_err(at(&path)), told)?;
        }
        let flushed = files.disk.flush_folder(&files.at(RESERVE));
        tell(flushed.map_err(at(RESERVE)), told)
    }

    /// Makes again what only starting and deleting use, when one of them ends. If it cannot, it is tried again after the next
    /// one, or with the rest. Nobody believes the reserve whole for this, so its folder is not flushed. It gives whether all
    /// of it is there.
    fn make_last(&self, files: &Files) -> bool {
        let mut last = self.pieces().take(self.size.last_files);
        let has_folder = files.has_folder(RESERVE).unwrap_or_default();
        has_folder && last.all(|(name, length)| make_piece(files, &name, length).is_ok())
    }
}

/// Makes a file of this length, if it is not there. One with bytes has its name only once it is really written, and until
/// then the one that there was stays. Its length is not enough to believe it: a copy may have left out what is empty, and
/// then it keeps nothing.
fn make_piece(files: &Files, name: &str, wanted: usize) -> io::Result<()> {
    let folder = files.at(RESERVE);
    let place = folder.join(name);
    let bytes = u64::try_from(wanted).map_err(io::Error::other)?;
    let found_there = found(files.disk.look(&place))?;
    if let Some(Thing::File { length, allocated }) = found_there
        && length == bytes
        && allocated >= bytes
    {
        return Ok(());
    }
    if wanted == 0 {
        // Being there is all that it has to do, and the folder is flushed after the last one.
        found(files.remove(&place))?;
        return files.disk.create(&place, b"").map(drop);
    }
    let unfinished = folder.join(format!("{UNFINISHED}{name}"));
    found(files.remove(&unfinished))?;
    files
        .disk
        .flush(files.disk.create(&unfinished, &vec![0; wanted])?)?;
    found(files.remove(&place))?;
    files.disk.link(&unfinished, &place)?;
    files.disk.remove(&unfinished)
}

/// Takes away the files whose name is one of these, and says whether there was something. What the disk refuses stays, and
/// the rest goes. The folder is flushed because some systems give back the room only then.
fn release(files: &Files, is_one: impl Fn(&str) -> bool) -> bool {
    let folder = files.at(RESERVE);
    let mut released = false;
    let names = files.names(RESERVE).unwrap_or_default();
    for name in names.iter().filter(|name| is_one(name)) {
        released |= files.disk.remove(&folder.join(name)).is_ok();
    }
    released && files.disk.flush_folder(&folder).is_ok()
}

/// What is strange or refused is told, and the rest goes on. That there is no room ends it.
fn tell(made: Result<(), Refused>, told: &mut Vec<StoreFailure>) -> Result<(), Refused> {
    match made {
        Err(refused) if refused.told() != StoreFailure::Unavailable => told.push(refused.told()),
        made => made?,
    }
    Ok(())
}

/// Of the day only its seconds are looked at. With a clock that goes back, or on another day, it may be tried before, or up
/// to ten seconds later.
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
