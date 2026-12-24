//! What it takes to write an event for certain, and to read and check a stream of 500 (PRF-1.6).

use std::error::Error;
use std::fs;
use std::hash::{BuildHasher, RandomState};
use std::time::{Duration, Instant};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{StoredEventBody, StoredEventBodyClear};
use nucifraga_contracts::{Identifier, Json, List, Object, UtcInstant, Whole};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{Known, NoRandomness, Randomness, Room, StreamName};
use nucifraga_store::{ClosedEvent, Directory, Outside, ReserveSize, Settings, SystemDisk};

const EVENTS: usize = 500;
/// The length of a body, as in the measure of the specification.
const BYTES: usize = 2048;

/// What the storage refuses is only printed: nothing here goes wrong.
macro_rules! good {
    ($answer:expr) => {
        $answer.map_err(|failure| format!("{failure:?}"))?
    };
}

struct Chance;

impl Randomness for Chance {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        for byte in bytes {
            [*byte, ..] = RandomState::new().hash_one(0).to_le_bytes();
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::temp_dir().join(format!("nucifraga-measure-{}", std::process::id()));
    let settings = Settings {
        path: path.clone(),
        replica: good!(Identifier::ours("r1")),
        reserve: ReserveSize {
            bytes: 0,
            files: 0,
            last_files: 0,
            last_bytes: 0,
        },
    };
    let now = good!(UtcInstant::ours("2026-12-23T10:00:00.000Z"));
    let outside = Outside {
        disk: Box::new(SystemDisk),
        clock: Box::new(FixedClock::at(now)),
        randomness: Box::new(Chance),
    };
    let directory = good!(Directory::open(settings, outside)).directory;
    let stream = StreamName {
        kind: StreamKind::Mission,
        id: good!(Identifier::ours("m1")),
    };
    let body = Object::new(vec![("said".to_owned(), Json::Text("a".repeat(BYTES)))]);
    let event = ClosedEvent {
        schema_version: good!(Whole::new(1)),
        body: StoredEventBody::Clear(good!(StoredEventBodyClear::new(body.unwrap_or_default()))),
    };
    let one = good!(List::new(vec![event]));

    let (mut writes, mut after) = (Vec::new(), Known::Nothing);
    for _ in 0..EVENTS {
        let begun = Instant::now();
        good!(directory.append(&stream, after, Room::Common, &one));
        writes.push(begun.elapsed());
        after = good!(directory.read(&stream, after))
            .last()
            .map_or(after, |event| Known::UpTo(event.n));
    }
    let mut reads = Vec::new();
    for _ in 0..20 {
        let begun = Instant::now();
        let events = good!(directory.read(&stream, Known::Nothing));
        reads.push(begun.elapsed());
        if events.len() != EVENTS {
            return Err("it did not read them all".into());
        }
    }
    println!(
        "measure: store_append_2kb {} nanoseconds",
        of_95(writes).as_nanos()
    );
    println!(
        "measure: store_read_500 {} nanoseconds",
        of_95(reads).as_nanos()
    );
    drop(directory);
    Ok(fs::remove_dir_all(path)?)
}

/// 95 of each 100 take this or less.
fn of_95(mut times: Vec<Duration>) -> Duration {
    times.sort_unstable();
    let place = times.len().saturating_mul(95) / 100;
    times.get(place).copied().unwrap_or_default()
}
