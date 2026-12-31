//! Compares two builds (PRF-1.4) by what it takes to write an event, closed with a key, and to read, check and open a stream
//! of 500. **Its numbers are only for that:** no flush is a true one, so they are not those of PRF-1.6.
//!
//! What the computer adds by itself is kept out: a flush has a fixed price, and of several rounds the best one counts.

/// Their files are in the folder of this one.
mod storage {
    pub(crate) mod of_95;
    pub(crate) mod steady_disk;
}

use std::error::Error;
use std::fs;
use std::time::{Duration, Instant};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Identifier, Json, List, Object, UtcInstant, Whole};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{Batch, Known, NewEvent, Owner, Room, Store, StreamName};
use nucifraga_store::{
    Directory, InstallationKey, Outside, ReserveSize, Settings, SystemRandomness,
};
use storage::of_95::of_95;
use storage::steady_disk::SteadyDisk;

/// Those of a stream.
const EVENTS: usize = 500;
/// Each one writes a stream from its beginning, and reads it.
const ROUNDS: usize = 4;
/// Those of a round.
const READS: usize = 25;
/// The length of a body, as in the measure of the specification.
const BYTES: usize = 2048;

/// What the storage refuses is only printed: nothing here goes wrong.
macro_rules! good {
    ($answer:expr) => {
        $answer.map_err(|failure| format!("{failure:?}"))?
    };
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::temp_dir().join(format!("nucifraga-measure-{}", std::process::id()));
    let settings = Settings {
        path: path.clone(),
        replica: good!(Identifier::ours("r1")),
        key: good!(InstallationKey::new(&SystemRandomness)),
        reserve: ReserveSize {
            bytes: 0,
            files: 0,
            last_files: 0,
            last_bytes: 0,
        },
    };
    let now = good!(UtcInstant::ours("2026-12-23T10:00:00.000Z"));
    let outside = Outside {
        disk: Box::new(SteadyDisk),
        clock: Box::new(FixedClock::at(now)),
        randomness: Box::new(SystemRandomness),
    };
    let directory = good!(Directory::open(settings, outside)).directory;
    let body = Object::new(vec![("said".to_owned(), Json::Text("a".repeat(BYTES)))]);
    let event = NewEvent {
        schema_version: good!(Whole::new(1)),
        body: good!(StoredEventBodyClear::new(body.unwrap_or_default())),
    };
    let mut one = Batch {
        stream: mission(0)?,
        after: Known::Nothing,
        owner: Owner::Company,
        room: Room::Common,
        events: good!(List::new(vec![event])),
    };

    let (mut writes, mut reads) = (Vec::new(), Vec::new());
    for round in 0..ROUNDS {
        one.stream = mission(round)?;
        writes.push(write(&directory, &mut one)?);
        reads.push(read(&directory, &one.stream)?);
    }
    println!(
        "measure: store_append_2kb {} nanoseconds",
        of_95(&writes).as_nanos()
    );
    println!(
        "measure: store_read_500 {} nanoseconds",
        of_95(&reads).as_nanos()
    );
    drop(directory);
    Ok(fs::remove_dir_all(path)?)
}

fn mission(number: usize) -> Result<StreamName, Box<dyn Error>> {
    Ok(StreamName {
        kind: StreamKind::Mission,
        id: good!(Identifier::ours(&format!("m{number}"))),
    })
}

/// How long each event of a new stream takes.
fn write(directory: &Directory, one: &mut Batch) -> Result<Vec<Duration>, Box<dyn Error>> {
    one.after = Known::Nothing;
    let mut times = Vec::new();
    for _ in 0..EVENTS {
        let begun = Instant::now();
        good!(directory.append(one));
        times.push(begun.elapsed());
        one.after = good!(directory.read(&one.stream, one.after))
            .last()
            .map_or(one.after, |event| Known::UpTo(event.number));
    }
    Ok(times)
}

/// How long each read of a whole stream takes.
fn read(directory: &Directory, stream: &StreamName) -> Result<Vec<Duration>, Box<dyn Error>> {
    let mut times = Vec::new();
    for _ in 0..READS {
        let begun = Instant::now();
        let events = good!(directory.read(stream, Known::Nothing));
        times.push(begun.elapsed());
        if events.len() != EVENTS {
            return Err("it did not read them all".into());
        }
    }
    Ok(times)
}
