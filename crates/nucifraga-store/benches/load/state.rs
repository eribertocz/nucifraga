//! A state of any size, all of it invented, with the shares of OPS-3.2: most of its objects are streams that ended, one in
//! five is a blob of evidence, and the rest are keys.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Identifier, Json, List, Object, Refusal, UtcInstant, Whole};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{
    Batch, Blob, EventNumber, Known, NewEvent, Owner, PersonalKey, Room, Store, StoreFailure,
    StreamName,
};
use nucifraga_store::{
    Created, Directory, Disk, InstallationKey, Outside, ReserveSize, Settings, SystemDisk,
    SystemRandomness, Thing,
};

use crate::Outcome;

/// Of ten objects, six streams with one batch, one of them with another one, two blobs and a key.
pub(crate) const OBJECTS_OF_A_TALK: usize = 10;
pub(crate) const STREAMS: usize = 6;
/// They make 10 GB of a million objects.
const BYTES_OF_EVENT: usize = 4_500;
pub(crate) const BYTES_OF_BLOB: usize = 26_000;
const PERSONS: usize = 200;
/// Two digits of the installation key, invented as everything else.
pub(crate) const KEY: &str = "0f";

/// How much was written.
pub(crate) struct Kept {
    pub(crate) objects: usize,
    pub(crate) bytes: u64,
}

pub(crate) fn key() -> Outcome<InstallationKey> {
    Ok(InstallationKey::of_file(KEY.repeat(32).as_bytes()).ok_or("it is not a key")?)
}

pub(crate) fn settings(path: &Path) -> Outcome<Settings> {
    Ok(Settings {
        path: path.to_owned(),
        replica: Identifier::ours("r1").map_err(refused)?,
        key: key()?,
        reserve: ReserveSize {
            bytes: 0,
            files: 0,
            last_files: 0,
            last_bytes: 0,
        },
    })
}

pub(crate) fn outside(disk: impl Disk + 'static) -> Outcome<Outside> {
    let now = UtcInstant::ours("2026-12-23T10:00:00.000Z").map_err(refused)?;
    Ok(Outside {
        disk: Box::new(disk),
        clock: Box::new(FixedClock::at(now)),
        randomness: Box::new(SystemRandomness),
    })
}

/// Writes them without flushing, which is not what is measured.
pub(crate) fn write(path: &Path, objects: usize) -> Outcome<Kept> {
    let opened = Directory::open(settings(path)?, outside(NeverFlushes)?);
    let store = opened.map_err(|failure| format!("{failure:?}"))?.directory;
    let talks = objects / OBJECTS_OF_A_TALK;
    for talk in 0..talks {
        let person = Identifier::ours(&format!("p{}", talk % PERSONS)).map_err(refused)?;
        let thing = Identifier::ours(&format!("c{talk}")).map_err(refused)?;
        let owner = Owner::Person(PersonalKey::new(person, Some(thing)).map_err(refused)?);
        for number in 0..STREAMS {
            let stream = stream(talk, number)?;
            append(&store, &stream, &owner, Known::Nothing)?;
            if number == 0 {
                let first = EventNumber::new(1).map_err(refused)?;
                append(&store, &stream, &owner, Known::UpTo(first))?;
                for fill in [0, 1] {
                    keep(&store, &stream, &owner, fill)?;
                }
            }
        }
    }
    let of_a_talk = STREAMS
        .saturating_add(1)
        .saturating_mul(BYTES_OF_EVENT)
        .saturating_add(BYTES_OF_BLOB.saturating_mul(2));
    Ok(Kept {
        objects: talks.saturating_mul(OBJECTS_OF_A_TALK),
        bytes: talks.saturating_mul(of_a_talk).try_into()?,
    })
}

pub(crate) fn stream(talk: usize, number: usize) -> Outcome<StreamName> {
    Ok(StreamName {
        kind: StreamKind::Mission,
        id: Identifier::ours(&format!("m{talk}-{number}")).map_err(refused)?,
    })
}

fn append(store: &Directory, stream: &StreamName, owner: &Owner, after: Known) -> Outcome<()> {
    let said = Json::Text("a".repeat(BYTES_OF_EVENT));
    let body = Object::new(vec![("said".to_owned(), said)]).unwrap_or_default();
    let event = NewEvent {
        schema_version: Whole::new(1).map_err(refused)?,
        body: StoredEventBodyClear::new(body).map_err(refused)?,
    };
    let batch = Batch {
        stream: stream.clone(),
        after,
        owner: owner.clone(),
        room: Room::Common,
        events: List::new(vec![event]).map_err(refused)?,
    };
    store.append(&batch).map(drop).map_err(failed)
}

fn keep(store: &Directory, stream: &StreamName, owner: &Owner, fill: u8) -> Outcome<()> {
    let blob = Blob {
        stream,
        owner,
        room: Room::Common,
        content: &vec![fill; BYTES_OF_BLOB],
    };
    store.keep(blob).map(drop).map_err(failed)
}

fn refused(refusal: Refusal) -> String {
    format!("{refusal:?}")
}

fn failed(failure: StoreFailure) -> Box<dyn std::error::Error> {
    format!("{failure:?}").into()
}

/// The disk of the computer, that leaves for later what it is asked to flush.
struct NeverFlushes;

impl Disk for NeverFlushes {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        SystemDisk.create(path, content)
    }

    fn flush(&self, _: Created) -> io::Result<()> {
        Ok(())
    }

    fn flush_file(&self, _: &Path) -> io::Result<()> {
        Ok(())
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.link(from, to)
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.replace(from, to)
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.move_to(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        SystemDisk.remove(path)
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.make_folder(path)
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.remove_folder(path)
    }

    fn flush_folder(&self, _: &Path) -> io::Result<()> {
        Ok(())
    }

    fn names(&self, path: &Path) -> io::Result<Vec<OsString>> {
        SystemDisk.names(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        SystemDisk.read(path)
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        SystemDisk.target(path)
    }

    fn look(&self, path: &Path) -> io::Result<Thing> {
        SystemDisk.look(path)
    }
}
