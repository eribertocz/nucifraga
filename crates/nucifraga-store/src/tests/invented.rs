//! What the tests share: folders that go when their test ends, streams and events.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{
    StoredEvent, StoredEventBody, StoredEventBodyClear,
};
use nucifraga_contracts::{Identifier, Json, List, Object, UtcInstant, Whole};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{
    Appended, Clock, EventNumber, Known, NoRandomness, Randomness, Room, StoreFailure, StreamName,
};

use crate::{
    ClosedEvent, Directory, Disk, OpenFailure, Opened, Outside, ReserveSize, Settings, SystemDisk,
};

static MADE: AtomicU64 = AtomicU64::new(0);

/// A number that no other test has.
fn next() -> u64 {
    MADE.fetch_add(1, Ordering::Relaxed)
}

pub(super) struct Scratch(PathBuf);

impl Scratch {
    pub(super) fn new() -> Self {
        let name = format!("nucifraga-store-{}-{}", std::process::id(), next());
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // A test that failed is told, and not that its folder could not be deleted.
        let deleted = fs::remove_dir_all(&self.0);
        assert!(deleted.is_ok() || std::thread::panicking());
    }
}

/// Bytes that no process gives twice, not even one that begins again.
pub(super) struct Chance;

impl Randomness for Chance {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        for (byte, given) in bytes.iter_mut().zip(next().to_le_bytes()) {
            *byte = given;
        }
        Ok(())
    }
}

/// It gives bytes only so many times.
pub(super) struct ChanceFor(pub(super) AtomicU64);

impl Randomness for ChanceFor {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        let left = self.0.load(Ordering::Relaxed);
        self.0
            .store(left.checked_sub(1).ok_or(NoRandomness)?, Ordering::Relaxed);
        Chance.fill(bytes)
    }
}

pub(super) const RESERVE: ReserveSize = ReserveSize {
    bytes: 1000,
    files: 3,
    last_files: 2,
    last_bytes: 100,
};

pub(super) fn open(path: &Path) -> Result<Directory, OpenFailure> {
    open_on(path, SystemDisk)
}

pub(super) fn open_on(path: &Path, disk: impl Disk + 'static) -> Result<Directory, OpenFailure> {
    open_with(path, disk, Chance)
}

/// Where nothing is damaged.
pub(super) fn open_with(
    path: &Path,
    disk: impl Disk + 'static,
    randomness: impl Randomness + 'static,
) -> Result<Directory, OpenFailure> {
    let Opened { directory, closed } = opened(path, disk, randomness, clock())?;
    assert_eq!(closed, []);
    Ok(directory)
}

/// With the list of what stays closed.
pub(super) fn opened(
    path: &Path,
    disk: impl Disk + 'static,
    randomness: impl Randomness + 'static,
    clock: impl Clock + 'static,
) -> Result<Opened, OpenFailure> {
    let settings = Settings {
        path: path.to_owned(),
        replica: Identifier::ours("r1").unwrap(),
        reserve: RESERVE,
    };
    let outside = Outside {
        disk: Box::new(disk),
        clock: Box::new(clock),
        randomness: Box::new(randomness),
    };
    Directory::open(settings, outside)
}

pub(super) fn instant(text: &str) -> UtcInstant {
    UtcInstant::ours(text).unwrap()
}

pub(super) fn clock() -> FixedClock {
    FixedClock::at(instant("2026-12-23T10:00:00.000Z"))
}

/// The mission with this identifier.
pub(super) fn stream(id: &str) -> StreamName {
    StreamName {
        kind: StreamKind::Mission,
        id: Identifier::ours(id).unwrap(),
    }
}

pub(super) fn known(number: i64) -> Known {
    match number {
        0 => Known::Nothing,
        number => Known::UpTo(EventNumber::new(number).unwrap()),
    }
}

/// An event that says `{"said": "<text>"}`, as its first version.
pub(super) fn event(text: &str) -> ClosedEvent {
    let member = ("said".to_owned(), Json::Text(text.to_owned()));
    let body = StoredEventBodyClear::new(Object::new(vec![member]).unwrap()).unwrap();
    ClosedEvent {
        schema_version: Whole::new(1).unwrap(),
        body: StoredEventBody::Clear(body),
    }
}

pub(super) fn events(texts: &[&str]) -> List<ClosedEvent, 1, 500> {
    List::new(texts.iter().map(|text| event(text)).collect()).unwrap()
}

pub(super) fn append(
    directory: &Directory,
    id: &str,
    after: i64,
    texts: &[&str],
) -> Result<Appended, StoreFailure> {
    directory.append(&stream(id), known(after), Room::Common, &events(texts))
}

/// Writes that nothing prevents.
pub(super) fn written(directory: &Directory, id: &str, after: i64, texts: &[&str]) {
    let answer = append(directory, id, after, texts).unwrap();
    let count = i64::try_from(texts.len()).unwrap();
    let last = after.checked_add(count).unwrap();
    assert_eq!(answer, Appended::Written(EventNumber::new(last).unwrap()));
}

/// All the events of a stream.
pub(super) fn read(directory: &Directory, id: &str) -> Result<Vec<StoredEvent>, StoreFailure> {
    let mut all: Vec<StoredEvent> = Vec::new();
    loop {
        let after = all
            .last()
            .map_or(Known::Nothing, |event| Known::UpTo(event.n));
        let next = directory.read(&stream(id), after)?;
        if next.is_empty() {
            return Ok(all);
        }
        all.extend(next);
    }
}

/// What a stream says, from its beginning to its end.
pub(super) fn said(directory: &Directory, id: &str) -> Result<Vec<String>, StoreFailure> {
    Ok(read(directory, id)?.iter().map(text).collect())
}

fn text(event: &StoredEvent) -> String {
    match &event.body {
        StoredEventBody::Clear(body) => match body.object().get("said") {
            Some(Json::Text(text)) => text.clone(),
            _ => panic!("it says nothing"),
        },
        StoredEventBody::Encrypted(_) => panic!("nothing is encrypted here"),
    }
}

/// Every file inside a folder, by its path with `/`, in order.
pub(super) fn paths(folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        if entry.file_type().unwrap().is_dir() {
            let inside = paths(&entry.path()).into_iter();
            found.extend(inside.map(|path| format!("{name}/{path}")));
        } else {
            found.push(name);
        }
    }
    found.sort();
    found
}
