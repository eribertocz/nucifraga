//! What is written in the storage, and what has to be found in it.

use std::hash::{BuildHasher, RandomState};
use std::path::Path;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{StoredEventBody, StoredEventBodyClear};
use nucifraga_contracts::{Hash, Identifier, Json, List, Object, Refusal, UtcInstant, Whole};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{Appended, EventNumber, Known, NoRandomness, Randomness, Room, StreamName};
use nucifraga_store::{ClosedEvent, Directory, Disk, Outside, ReserveSize, Settings};

use crate::Outcome;

/// Small, so that each copy has little to write.
pub(crate) const RESERVE: ReserveSize = ReserveSize {
    bytes: 1000,
    files: 3,
    last_files: 2,
    last_bytes: 100,
};
/// Of many blocks. An event is short, and a file system may keep it beside its name.
static BLOB: [u8; 100_000] = [7; 100_000];

/// One thing that is asked for.
#[derive(Clone, Copy)]
pub(crate) enum Act {
    /// Of the first stream or of the second one.
    Append(usize),
    /// In the first one.
    Keep,
    /// The first one.
    Delete,
}

pub(crate) const ACTS: [Act; 6] = [
    Act::Append(0),
    Act::Append(1),
    Act::Keep,
    Act::Append(0),
    Act::Delete,
    Act::Append(1),
];

/// How many events each stream has, and whether the first one has the blob.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Held {
    events: [i64; 2],
    blob: bool,
}

impl Held {
    pub(crate) fn look(directory: &Directory) -> Outcome<Self> {
        let count = |place| -> Outcome<i64> {
            let events = directory
                .read(&stream(place)?, Known::Nothing)
                .map_err(|failure| format!("{failure:?}"))?;
            Ok(events.last().map_or(0, |event| event.n.get()))
        };
        let blob = directory
            .blob(&stream(0)?, &Hash::of_bytes(&BLOB))
            .map_err(|failure| format!("{failure:?}"))?;
        Ok(Self {
            events: [count(0)?, count(1)?],
            blob: blob.is_some(),
        })
    }
}

impl Act {
    pub(crate) fn after(self, held: Held) -> Held {
        let [first, second] = held.events;
        match self {
            Self::Append(0) => Held {
                events: [first.saturating_add(1), second],
                ..held
            },
            Self::Append(_) => Held {
                events: [first, second.saturating_add(1)],
                ..held
            },
            Self::Keep => Held { blob: true, ..held },
            Self::Delete => Held {
                events: [0, second],
                blob: false,
            },
        }
    }

    pub(crate) fn ask(self, directory: &Directory, held: Held) -> Outcome<()> {
        let asked = match self {
            Self::Append(place) => {
                let [first, second] = held.events;
                let after = if place == 0 { first } else { second };
                return append(directory, place, after, Room::Common);
            }
            Self::Keep => directory.keep(&stream(0)?, Room::Common, &BLOB).map(drop),
            Self::Delete => directory.delete(&stream(0)?),
        };
        asked.map_err(|failure| format!("{failure:?}").into())
    }
}

/// Looks at whether a stream has these events and no more.
pub(crate) fn has_events(directory: &Directory, place: usize, count: i64) -> Outcome<()> {
    let events = directory
        .read(&stream(place)?, Known::Nothing)
        .map_err(|failure| format!("{failure:?}"))?;
    if events.last().is_some_and(|event| event.n.get() == count) {
        Ok(())
    } else {
        Err(format!("the stream has {} events, and not {count}", events.len()).into())
    }
}

/// Writes an event after the one with this number.
pub(crate) fn append(directory: &Directory, place: usize, after: i64, room: Room) -> Outcome<()> {
    let after = match after {
        0 => Known::Nothing,
        after => Known::UpTo(EventNumber::new(after).map_err(refused)?),
    };
    let body = Object::new(vec![("said".to_owned(), Json::Text("a".to_owned()))]);
    let event = ClosedEvent {
        schema_version: Whole::new(1).map_err(refused)?,
        body: StoredEventBody::Clear(
            StoredEventBodyClear::new(body.unwrap_or_default()).map_err(refused)?,
        ),
    };
    let events = List::new(vec![event]).map_err(refused)?;
    match directory.append(&stream(place)?, after, room, &events) {
        Ok(Appended::Written(_)) => Ok(()),
        other => Err(format!("{other:?}").into()),
    }
}

/// Not the same in two starts, because what a cut left has the names that the first one gave.
struct Chance;

impl Randomness for Chance {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        for part in bytes.chunks_mut(8) {
            let random = RandomState::new().hash_one(part.len());
            part.copy_from_slice(random.to_le_bytes().get(..part.len()).ok_or(NoRandomness)?);
        }
        Ok(())
    }
}

pub(crate) fn open(
    folder: &Path,
    disk: impl Disk + 'static,
    reserve: ReserveSize,
) -> Outcome<Directory> {
    let settings = Settings {
        path: folder.join("storage"),
        replica: Identifier::ours("r1").map_err(refused)?,
        reserve,
    };
    let now = UtcInstant::ours("2026-12-23T10:00:00.000Z").map_err(refused)?;
    let outside = Outside {
        disk: Box::new(disk),
        clock: Box::new(FixedClock::at(now)),
        randomness: Box::new(Chance),
    };
    let opened = Directory::open(settings, outside).map_err(|failure| format!("{failure:?}"))?;
    match opened.closed.first() {
        Some(path) => Err(format!("{} stays closed", path.as_str()).into()),
        None => Ok(opened.directory),
    }
}

pub(crate) fn stream(place: usize) -> Outcome<StreamName> {
    Ok(StreamName {
        kind: StreamKind::Mission,
        id: Identifier::ours(&format!("m{place}")).map_err(refused)?,
    })
}

fn refused(refusal: Refusal) -> String {
    format!("{refusal:?}")
}
