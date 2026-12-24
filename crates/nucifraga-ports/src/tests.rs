use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Code, Hash, Identifier, List, Shape, UtcInstant, Whole};

use crate::doubles::{CountedRandomness, FixedClock, MemoryStore};
use crate::{
    Appended, Batch, Blob, Body, Clock, Event, EventNumber, NewEvent, NoRandomness, Owner,
    PersonalKey, Randomness, Room, Store, StoreFailure, StoredPath, StreamName,
};

fn instant(text: &str) -> UtcInstant {
    UtcInstant::ours(text).unwrap()
}

fn store() -> MemoryStore<FixedClock> {
    let clock = FixedClock::at(instant("2026-12-23T10:00:00.000Z"));
    MemoryStore::new(clock, Identifier::ours("r1").unwrap())
}

fn stream(id: &str) -> StreamName {
    StreamName {
        kind: StreamKind::Conversation,
        id: Identifier::ours(id).unwrap(),
    }
}

fn key(person: &str, thing: Option<&str>) -> PersonalKey {
    PersonalKey {
        person: Identifier::ours(person).unwrap(),
        thing: thing.map(|thing| Identifier::ours(thing).unwrap()),
    }
}

/// The body `{"said": <number>}`.
fn body(number: i64) -> StoredEventBodyClear {
    StoredEventBodyClear::read(format!("{{\"said\": {number}}}").as_bytes()).unwrap()
}

fn batch(id: &str, after: i64, said: &[i64], owner: Owner) -> Batch {
    let event = |number: &i64| NewEvent {
        schema_version: Whole::new(1).unwrap(),
        body: body(*number),
    };
    Batch {
        stream: stream(id),
        after: number(after),
        owner,
        room: Room::Common,
        events: List::new(said.iter().map(event).collect()).unwrap(),
    }
}

fn number(number: i64) -> EventNumber {
    EventNumber::new(number).unwrap()
}

fn bodies(events: Vec<Event>) -> Vec<Body> {
    events.into_iter().map(|event| event.body).collect()
}

#[test]
fn sto_1_2_only_whoever_knows_the_end_of_a_stream_writes_in_it() {
    let store = store();
    let append = |after, said: &[i64]| store.append(&batch("a", after, said, Owner::Company));
    assert_eq!(append(0, &[1, 2]), Ok(Appended::Written(number(2))));
    assert_eq!(append(0, &[3]), Ok(Appended::EndsElsewhere));
    assert_eq!(append(3, &[4]), Ok(Appended::EndsElsewhere));
    assert_eq!(append(2, &[3]), Ok(Appended::Written(number(3))));
    let events = store.read(&stream("a"), number(1)).unwrap();
    let numbers: Vec<i64> = events.iter().map(|event| event.number.get()).collect();
    assert_eq!(numbers, [2, 3]);
    assert_eq!(events[0].at, instant("2026-12-23T10:00:00.000Z"));
    assert_eq!(events[0].replica.as_str(), "r1");
    assert_eq!(
        bodies(events),
        [Body::Readable(body(2)), Body::Readable(body(3))]
    );
    assert_eq!(store.read(&stream("a"), number(3)), Ok(Vec::new()));
    assert_eq!(store.read(&stream("b"), number(0)), Ok(Vec::new()));
    store.delete(&stream("a")).unwrap();
    assert_eq!(store.read(&stream("a"), number(0)), Ok(Vec::new()));
}

#[test]
fn sto_1_2_a_blob_has_the_name_of_its_content() {
    let store = store();
    let blob = Blob {
        owner: &Owner::Company,
        room: Room::Common,
        content: b"abc",
    };
    let name = store.keep(blob).unwrap();
    assert_eq!(name, Hash::of_bytes(b"abc"));
    assert_eq!(store.blob(&name), Ok(Some(b"abc".to_vec())));
    assert_eq!(store.blob(&Hash::of_bytes(b"other")), Ok(None));
}

#[test]
fn sto_3_5_what_a_destroyed_key_closed_cannot_be_read() {
    let store = store();
    let owners = [
        ("company", Owner::Company),
        ("clear", Owner::Nobody),
        ("person", Owner::Person(key("p1", None))),
        ("thing", Owner::Person(key("p1", Some("c1")))),
        ("other", Owner::Person(key("p2", None))),
    ];
    let mut blobs = Vec::new();
    for (id, owner) in &owners {
        store.append(&batch(id, 0, &[1], owner.clone())).unwrap();
        let blob = Blob {
            owner,
            room: Room::Common,
            content: id.as_bytes(),
        };
        blobs.push((*id, store.keep(blob).unwrap()));
    }
    let closed = || -> Vec<&str> {
        let is_closed = |(id, blob): &&(&'static str, Hash)| {
            let events = store.read(&stream(id), number(0)).unwrap();
            let destroyed = bodies(events) == [Body::Destroyed];
            assert_eq!(destroyed, store.blob(blob).unwrap().is_none(), "{id}");
            destroyed
        };
        blobs.iter().filter(is_closed).map(|(id, _)| *id).collect()
    };
    assert_eq!(closed(), [""; 0]);
    store.destroy(&key("p1", Some("c1"))).unwrap();
    assert_eq!(closed(), ["thing"]);
    store.destroy(&key("p1", None)).unwrap();
    assert_eq!(closed(), ["person", "thing"]);
}

#[test]
fn sto_1_10_a_full_store_takes_only_the_last_acts() {
    let store = store();
    store.fill();
    let mut batch = batch("a", 0, &[1], Owner::Company);
    let mut blob = Blob {
        owner: &Owner::Company,
        room: Room::Common,
        content: b"abc",
    };
    assert_eq!(store.append(&batch), Err(StoreFailure::Unavailable));
    assert_eq!(store.keep(blob), Err(StoreFailure::Unavailable));
    (batch.room, blob.room) = (Room::LastActs, Room::LastActs);
    assert!(store.append(&batch).is_ok() && store.keep(blob).is_ok());
}

#[test]
fn eng_1_4_every_failure_of_a_port_has_its_code() {
    let path = StoredPath::ours("streams/audit/r1/000000000001").unwrap();
    for (failure, code) in [
        (StoreFailure::Damaged(path), Code::StoDamaged),
        (StoreFailure::Unavailable, Code::StoUnavailable),
        (StoreFailure::TooLarge, Code::LimTooLarge),
    ] {
        assert_eq!(failure.code(), code);
    }
    assert_eq!(NoRandomness.code(), Code::ApiInternal);
}

#[test]
fn eng_1_5_the_doubles_give_the_same_in_every_run() {
    let clock = FixedClock::at(instant("2026-12-23T10:00:00.000Z"));
    assert_eq!(clock.now(), clock.now());
    clock.put(instant("2027-12-23T10:00:00.000Z"));
    assert!(clock.now() > instant("2026-12-23T10:00:00.000Z"));
    let given = |randomness: &CountedRandomness| {
        let mut bytes = [9; 12];
        randomness.fill(&mut bytes).unwrap();
        bytes
    };
    let (one, other) = (CountedRandomness::default(), CountedRandomness::default());
    let first = given(&one);
    assert_eq!(first, given(&other));
    assert_ne!(first, given(&one));
}

#[test]
fn eng_1_13_an_event_does_not_print_what_it_says() {
    let batch = batch("a", 0, &[4242], Owner::Person(key("ana", None)));
    let printed = format!("{batch:?} {:?}", Body::Readable(body(4242)));
    assert!(
        !printed.contains("4242") && !printed.contains("ana"),
        "{printed}"
    );
}
