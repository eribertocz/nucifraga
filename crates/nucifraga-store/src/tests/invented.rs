//! What the tests share: folders that go when their test ends, streams and events.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{
    StoredEvent, StoredEventBody, StoredEventBodyClear,
};
use nucifraga_contracts::{Hash, Identifier, Json, List, Object, UtcInstant, Whole};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{
    Appended, Batch, Clock, EventNumber, Known, NewEvent, NoRandomness, Owner, Randomness, Room,
    Store, StoreFailure, StreamName,
};

use crate::shown_path::shown_name;
use crate::{
    Directory, Disk, InstallationKey, OpenFailure, Opened, Outside, ReserveSize, Settings,
    SystemDisk, Thing,
};

static MADE: AtomicU64 = AtomicU64::new(0);

/// A number that no other test has.
pub(super) fn next() -> u64 {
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

/// The installation key of the tests.
pub(super) const KEY: u8 = 0x0f;

pub(super) fn key(byte: u8) -> InstallationKey {
    InstallationKey::of_file(format!("{byte:02x}").repeat(32).as_bytes()).unwrap()
}

/// What is stored, as it is: the tests of what does not depend on a key ask for it here, and write in clear.
pub(super) trait Stored {
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<StoredEvent>, StoreFailure>;

    fn append(
        &self,
        stream: &StreamName,
        after: Known,
        room: Room,
        events: &List<NewEvent, 1, 500>,
    ) -> Result<Appended, StoreFailure>;

    fn keep(&self, stream: &StreamName, room: Room, stored: &[u8]) -> Result<Hash, StoreFailure>;

    fn blob(&self, stream: &StreamName, name: &Hash) -> Result<Option<Vec<u8>>, StoreFailure>;

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure>;
}

impl Stored for Directory {
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<StoredEvent>, StoreFailure> {
        self.read_stored(&mut self.state(), stream, after)
    }

    fn append(
        &self,
        stream: &StreamName,
        after: Known,
        room: Room,
        events: &List<NewEvent, 1, 500>,
    ) -> Result<Appended, StoreFailure> {
        let batch = Batch {
            stream: stream.clone(),
            after,
            owner: Owner::Nobody,
            room,
            events: events.clone(),
        };
        Store::append(self, &batch)
    }

    fn keep(&self, stream: &StreamName, room: Room, stored: &[u8]) -> Result<Hash, StoreFailure> {
        let mut state = self.state();
        self.look(&mut state, stream)?;
        self.keep_stored(&mut state, stream, room.into(), stored)
    }

    fn blob(&self, stream: &StreamName, name: &Hash) -> Result<Option<Vec<u8>>, StoreFailure> {
        self.stored_blob(&mut self.state(), stream, name)
    }

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        Store::delete(self, stream)
    }
}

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

/// Started, and with all that was left half done in its streams already ended, as the service does once it is ready. With the
/// list of what stays closed.
pub(super) fn opened(
    path: &Path,
    disk: impl Disk + 'static,
    randomness: impl Randomness + 'static,
    clock: impl Clock + 'static,
) -> Result<Opened, OpenFailure> {
    and_tidied(started(path, disk, randomness, clock)?)
}

pub(super) fn and_tidied(mut opened: Opened) -> Result<Opened, OpenFailure> {
    opened.closed.extend(tidied(&opened.directory));
    if opened.closed.contains(&StoreFailure::Unavailable) {
        return Err(OpenFailure::Unavailable);
    }
    Ok(opened)
}

/// What is told of what was left half done.
pub(super) fn tidied(directory: &Directory) -> Vec<StoreFailure> {
    let mut told = Vec::new();
    directory.end_half_done(&|| false, &mut |failure| told.push(failure));
    told
}

/// Ready, and nothing more.
pub(super) fn started(
    path: &Path,
    disk: impl Disk + 'static,
    randomness: impl Randomness + 'static,
    clock: impl Clock + 'static,
) -> Result<Opened, OpenFailure> {
    let settings = Settings {
        path: path.to_owned(),
        replica: Identifier::ours("r1").unwrap(),
        key: key(KEY),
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
pub(super) fn event(text: &str) -> NewEvent {
    let member = ("said".to_owned(), Json::Text(text.to_owned()));
    let body = StoredEventBodyClear::new(Object::new(vec![member]).unwrap()).unwrap();
    NewEvent {
        schema_version: Whole::new(1).unwrap(),
        body,
    }
}

pub(super) fn events(texts: &[&str]) -> List<NewEvent, 1, 500> {
    List::new(texts.iter().map(|text| event(text)).collect()).unwrap()
}

pub(super) fn append(
    directory: &Directory,
    id: &str,
    after: i64,
    texts: &[&str],
) -> Result<Appended, StoreFailure> {
    let events = events(texts);
    Stored::append(directory, &stream(id), known(after), Room::Common, &events)
}

/// The number of the last event of a batch that was written.
pub(super) fn last_of(answer: &Appended) -> Option<i64> {
    match answer {
        Appended::Written(written) => Some(written.last.get()),
        _ => None,
    }
}

/// Writes that nothing prevents.
pub(super) fn written(directory: &Directory, id: &str, after: i64, texts: &[&str]) {
    let answer = append(directory, id, after, texts).unwrap();
    let count = i64::try_from(texts.len()).unwrap();
    let last = after.checked_add(count).unwrap();
    assert_eq!(last_of(&answer), Some(last));
}

/// All the events of a stream.
pub(super) fn read(directory: &Directory, id: &str) -> Result<Vec<StoredEvent>, StoreFailure> {
    let mut all: Vec<StoredEvent> = Vec::new();
    loop {
        let after = all
            .last()
            .map_or(Known::Nothing, |event| Known::UpTo(event.n));
        let next = Stored::read(directory, &stream(id), after)?;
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

/// What a folder holds, as it is shown.
pub(super) fn names_on(disk: &dyn Disk, folder: &Path) -> Vec<String> {
    let names = disk.names(folder).unwrap();
    names.iter().map(|name| shown_name(name)).collect()
}

/// Every file inside a folder, by its path with `/`, in order.
pub(super) fn paths(folder: &Path) -> Vec<String> {
    paths_on(&SystemDisk, folder)
}

/// The same, of any disk.
pub(super) fn paths_on(disk: &dyn Disk, folder: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for name in disk.names(folder).unwrap() {
        let path = folder.join(&name);
        let name = shown_name(&name);
        if disk.look(&path).unwrap() == Thing::Folder {
            let inside = paths_on(disk, &path).into_iter();
            found.extend(inside.map(|path| format!("{name}/{path}")));
        } else {
            found.push(name);
        }
    }
    found.sort();
    found
}
