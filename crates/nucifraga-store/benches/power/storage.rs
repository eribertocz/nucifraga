//! What is written in the storage, and what has to be found in it.

use std::path::Path;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Hash, Identifier, Json, List, Object, Refusal, UtcInstant, Whole};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{
    Appended, Batch, Blob, Content, Event, EventNumber, Known, NewEvent, Owner, PersonalKey, Room,
    Store, StoreFailure, StreamName,
};
use nucifraga_store::{
    Directory, Disk, InstallationKey, Outside, ReserveSize, Settings, SystemRandomness,
};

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
    /// The key of the second one, for ever.
    Destroy,
}

pub(crate) const ACTS: [Act; 7] = [
    Act::Append(0),
    Act::Append(1),
    Act::Keep,
    Act::Append(0),
    Act::Delete,
    Act::Append(1),
    Act::Destroy,
];

/// How many events each stream has, whether the first one has the blob, and whether the second one can no longer be read.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Held {
    events: [i64; 2],
    blob: bool,
    is_over: bool,
}

impl Held {
    pub(crate) fn look(directory: &Directory) -> Outcome<Self> {
        let read = |place| -> Outcome<_> {
            let events = directory.read(&stream(place)?, Known::Nothing);
            Ok(events.map_err(|failure| format!("{failure:?}"))?)
        };
        let (first, second) = (read(0)?, read(1)?);
        // The first stream is in clear, so the name of its blob is known.
        let name = Hash::of_bytes(&[b"\n", &BLOB[..]].concat());
        let blob = directory.blob(&stream(0)?, &name);
        let blob = blob.map_err(|failure| format!("{failure:?}"))?;
        let last = |events: &[Event]| events.last().map_or(0, |event| event.number.get());
        let mut bodies = second.iter().map(|event| &event.body);
        Ok(Self {
            events: [last(&first), last(&second)],
            blob: blob.is_some(),
            is_over: bodies.any(|body| matches!(body, Content::Destroyed)),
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
                ..held
            },
            Self::Destroy => Held {
                is_over: true,
                ..held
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
            Self::Keep => keep(directory, &stream(0)?, Room::Common, &BLOB),
            Self::Delete => directory.delete(&stream(0)?),
            Self::Destroy => directory.destroy(&key_of(1)?),
        };
        asked.map_err(|failure| format!("{failure:?}").into())
    }
}

/// Looks at whether a stream has these events and no more.
pub(crate) fn has_events(directory: &Directory, place: usize, count: i64) -> Outcome<()> {
    let events = directory
        .read(&stream(place)?, Known::Nothing)
        .map_err(|failure| format!("{failure:?}"))?;
    if events
        .last()
        .is_some_and(|event| event.number.get() == count)
    {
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
    let event = NewEvent {
        schema_version: Whole::new(1).map_err(refused)?,
        body: StoredEventBodyClear::new(body.unwrap_or_default()).map_err(refused)?,
    };
    let batch = Batch {
        stream: stream(place)?,
        after,
        owner: match place {
            0 => Owner::Nobody,
            place => Owner::Person(key_of(place)?),
        },
        room,
        events: List::new(vec![event]).map_err(refused)?,
    };
    match directory.append(&batch) {
        Ok(Appended::Written(_)) => Ok(()),
        other => Err(format!("{other:?}").into()),
    }
}

/// Keeps a blob in clear.
pub(crate) fn keep(
    directory: &Directory,
    stream: &StreamName,
    room: Room,
    content: &[u8],
) -> Result<(), StoreFailure> {
    let owner = &Owner::Nobody;
    let blob = Blob {
        stream,
        owner,
        room,
        content,
    };
    directory.keep(blob).map(drop)
}

/// The key of a stream, which is wrapped by that of its person.
fn key_of(place: usize) -> Outcome<PersonalKey> {
    let person = Identifier::ours("ana").map_err(refused)?;
    Ok(PersonalKey::new(person, Some(stream(place)?.id)).map_err(refused)?)
}

pub(crate) fn open(
    folder: &Path,
    disk: impl Disk + 'static,
    reserve: ReserveSize,
) -> Outcome<Directory> {
    let settings = Settings {
        path: folder.join("storage"),
        replica: Identifier::ours("r1").map_err(refused)?,
        key: InstallationKey::of_file("0f".repeat(32).as_bytes()).ok_or("it is not a key")?,
        reserve,
    };
    let opened =
        Directory::open(settings, outside(disk)?).map_err(|failure| format!("{failure:?}"))?;
    match opened.closed.first() {
        Some(closed) => Err(format!("it stays closed: {closed:?}").into()),
        None => Ok(opened.directory),
    }
}

pub(crate) fn outside(disk: impl Disk + 'static) -> Outcome<Outside> {
    let now = UtcInstant::ours("2026-12-23T10:00:00.000Z").map_err(refused)?;
    Ok(Outside {
        disk: Box::new(disk),
        clock: Box::new(FixedClock::at(now)),
        randomness: Box::new(SystemRandomness),
    })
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
