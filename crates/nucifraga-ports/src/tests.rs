mod broken;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Code, Hash, Identifier, List, Refusal, Shape, UtcInstant, Whole};

use crate::doubles::{CountedRandomness, FixedClock, MemoryStore, suite};
use crate::{
    Appended, Batch, Blob, Clock, Content, Event, EventNumber, Known, NewEvent, NoRandomness,
    Owner, PersonalKey, Randomness, Room, Store, StoreFailure, StoredPath, StreamName,
};

fn instant(text: &str) -> UtcInstant {
    UtcInstant::ours(text).unwrap()
}

fn store() -> MemoryStore<FixedClock> {
    let clock = FixedClock::at(instant("2026-12-23T10:00:00.000Z"));
    MemoryStore::new(clock, Identifier::ours("r1").unwrap())
}

/// Both lists of the suite.
fn cases() -> impl Iterator<Item = (&'static str, suite::Case)> {
    suite::CASES_WITHOUT_KEYS
        .into_iter()
        .chain(suite::CASES_OF_KEYS)
}

fn stream() -> StreamName {
    StreamName {
        kind: StreamKind::Conversation,
        id: Identifier::ours("c1").unwrap(),
    }
}

/// One event that says the secret of the tests.
fn batch(owner: Owner) -> Batch {
    let event = NewEvent {
        schema_version: Whole::new(1).unwrap(),
        body: StoredEventBodyClear::read(br#"{"salary": 4242}"#).unwrap(),
    };
    Batch {
        stream: stream(),
        after: Known::Nothing,
        owner,
        room: Room::Common,
        events: List::new(vec![event]).unwrap(),
    }
}

#[test]
fn sto_1_1_the_store_in_memory_passes_the_suite_of_the_port() {
    let one = store();
    for (name, case) in cases() {
        assert_eq!(case(&one), Ok(()), "{name}");
        assert_eq!(case(&store()), Ok(()), "{name}, alone");
    }
}

#[test]
fn sto_1_2_an_event_says_when_and_who_wrote_it() {
    let store = store();
    store.append(&batch(Owner::Company)).unwrap();
    let events = store.read(&stream(), Known::Nothing).unwrap();
    assert_eq!(events[0].at, instant("2026-12-23T10:00:00.000Z"));
    assert_eq!(events[0].replica.as_str(), "r1");
    assert_eq!(events[0].schema_version.get(), 1);
}

#[test]
fn sto_1_10_a_full_store_takes_only_the_last_acts() {
    let store = store();
    store.fill();
    let stream = stream();
    let mut batch = batch(Owner::Company);
    let mut blob = Blob {
        stream: &stream,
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
        (StoreFailure::Damaged(path.clone()), Code::StoDamaged),
        (StoreFailure::Refused(path), Code::StoUnavailable),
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

fn personal(person: &str, thing: Option<&str>) -> Result<PersonalKey, Refusal> {
    let thing = thing.map(|thing| Identifier::ours(thing).unwrap());
    PersonalKey::new(Identifier::ours(person).unwrap(), thing)
}

/// Destroying one of these would end the whole storage, or everything of a person.
#[test]
fn fmt_5_8_no_person_is_nobody_and_no_thing_has_the_name_of_a_key_of_the_person() {
    for (person, thing) in [
        ("_", None),
        ("_", Some("names")),
        ("ana", Some("person-1")),
        ("ana", Some("person-01")),
        ("ana", Some("person-12")),
    ] {
        assert!(personal(person, thing).is_err(), "{person} {thing:?}");
    }
    for thing in [
        None,
        Some("c1"),
        Some("person-1a"),
        Some("persons-1"),
        Some("_"),
    ] {
        assert!(personal("ana", thing).is_ok(), "{thing:?}");
    }
}

/// All that goes through the ports with a content or with whose it is.
#[test]
fn eng_1_13_no_port_prints_what_it_carries() {
    let person = personal("ana", Some("letter")).unwrap();
    let (stream, owner) = (stream(), Owner::Person(person));
    let batch = batch(owner.clone());
    let body = Content::Readable(batch.events.items()[0].body.clone());
    let event = Event {
        number: EventNumber::new(1).unwrap(),
        hash: Hash::of_bytes(b""),
        at: instant("2026-12-23T10:00:00.000Z"),
        replica: Identifier::ours("r1").unwrap(),
        schema_version: Whole::new(1).unwrap(),
        body: body.clone(),
    };
    let blob = Blob {
        stream: &stream,
        owner: &owner,
        room: Room::Common,
        content: b"4242",
    };
    let content = Some(Content::Readable(blob.content.to_vec()));
    let failure = StoreFailure::Damaged(StoredPath::ours("keys/ana/letter").unwrap());
    let printed = format!("{batch:?} {body:?} {event:?} {blob:?} {content:?} {failure:?}");
    // The last ones are the bytes of `4242`, as a list prints them.
    for held in ["salary", "4242", "ana", "letter", "52, 50"] {
        assert!(!printed.contains(held), "{printed}");
    }
}

/// Calculated apart, as `models/record.py` does, with the clock and the replica of these tests.
#[test]
fn fmt_4_1_the_first_event_of_a_chain_has_the_hash_of_the_example() {
    for (seal, expected) in [
        (
            "null".to_owned(),
            "2041ceb63efc6ba1853424106e15816003e2997d52f1a8acf280f8ecb672dbd2",
        ),
        (
            format!("\"{}\"", "ab".repeat(32)),
            "01246c4ae97bcb51cc6774cd782049186b351f0591b30e9444df43aa7f330d9f",
        ),
    ] {
        let start = format!(
            r#"{{"contract": "nucifraga.audit_start", "contract_version": "1.0.0", "installation": "3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d", "replica": "r1", "seal": {seal}}}"#
        );
        let store = store();
        let stream = StreamName::audit(&Identifier::ours("r1").unwrap());
        let event = NewEvent {
            schema_version: Whole::new(1).unwrap(),
            body: StoredEventBodyClear::read(start.as_bytes()).unwrap(),
        };
        let batch = Batch {
            stream: stream.clone(),
            after: Known::Nothing,
            owner: Owner::Nobody,
            room: Room::Common,
            events: List::new(vec![event]).unwrap(),
        };
        let Ok(Appended::Written(written)) = Store::append(&store, &batch) else {
            panic!("it is not written")
        };
        assert_eq!(written.hashes[0].as_str(), expected);
        let read = Store::read(&store, &stream, Known::Nothing).unwrap();
        assert_eq!(read[0].hash, written.hashes[0]);
    }
}
