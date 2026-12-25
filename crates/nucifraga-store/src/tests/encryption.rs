//! What is written, byte for byte (FMT-5.1, FMT-5.2, FMT-5.3), and that it opens only in its place (STO-3.3).

use std::fs;
use std::path::Path;

use nucifraga_contracts::types::stored_event_1::StoredEventBody;
use nucifraga_contracts::{Hash, UtcInstant};
use nucifraga_ports::{Batch, Content, NoRandomness, Owner, Randomness, Room, Store, StoreFailure};

use super::invented::{KEY, Scratch, Stored, events, key, known, paths, stream};
use super::owned::{
    BLOB, SAID, ana, append, blob, contents, conversation, keep, kept, open_on, said, talk, written,
};
use crate::cipher::{InstallationKey, Key};
use crate::layout::path;
use crate::summed::summed;
use crate::{SystemDisk, SystemRandomness};

fn bytes(digits: &str) -> Vec<u8> {
    let digits = digits.as_bytes().chunks(2);
    let byte = |pair: &[u8]| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
    digits.map(byte).collect()
}

/// It gives always the same.
struct Fixed(Vec<u8>);

impl Randomness for Fixed {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        bytes.copy_from_slice(&self.0);
        Ok(())
    }
}

/// Test cases 13, 14 and 16 of "The Galois/Counter Mode of Operation (GCM)", of McGrew and Viega, those of 256 bits with a
/// nonce of 96. In each one: key, nonce, text, associated data, encrypted text and tag.
const PUBLISHED: [[&str; 6]; 3] = [
    [
        "0000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000",
        "",
        "",
        "",
        "530f8afbc74536b9a963b4f1c4cb738b",
    ],
    [
        "0000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000",
        "00000000000000000000000000000000",
        "",
        "cea7403d4d606b6e074ec5d3baf39d18",
        "d0d1c8a799996bf0265b98b5d48ab919",
    ],
    [
        "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308",
        "cafebabefacedbaddecaf888",
        "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a721c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39",
        "feedfacedeadbeeffeedfacedeadbeefabaddad2",
        "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662",
        "76fc6ece0f4e1768cddf8853bb2d551b",
    ],
];

#[test]
fn fmt_5_1_the_published_vectors_of_aes_256_gcm() {
    for case in PUBLISHED {
        let [key, nonce, text, associated, encrypted, tag] = case.map(bytes);
        let key = Key::of_bytes(&key).unwrap();
        let expected = [&nonce[..], &encrypted, &tag].concat();
        let closed = key.close(&Fixed(nonce), &text, &associated).unwrap();
        assert_eq!(closed, expected);
        assert_eq!(*key.open(&closed, &associated).unwrap(), text);
    }
}

/// The nonce, the text and the tag, and what is associated.
#[test]
fn fmt_5_1_with_any_byte_changed_it_does_not_open() {
    let key = Key::new(&SystemRandomness).unwrap();
    let closed = key.close(&SystemRandomness, b"a text", b"a place").unwrap();
    assert_eq!(closed.len(), 12 + 6 + 16);
    assert_eq!(*key.open(&closed, b"a place").unwrap(), b"a text");
    for at in 0..closed.len() {
        let mut changed = closed.clone();
        changed[at] ^= 1;
        assert!(key.open(&changed, b"a place").is_none(), "{at}");
        assert!(key.open(&closed[..at], b"a place").is_none(), "{at}");
    }
    assert!(key.open(&closed, b"a placf").is_none());
    let other = Key::new(&SystemRandomness).unwrap();
    assert!(other.open(&closed, b"a place").is_none());
}

/// Two contents that are the same are never the same bytes.
#[test]
fn sto_3_2_each_encryption_has_its_own_nonce() {
    let key = Key::new(&SystemRandomness).unwrap();
    let nonce = || key.close(&SystemRandomness, b"a", b"").unwrap()[..12].to_vec();
    assert_ne!(nonce(), nonce());
}

#[test]
fn thr_4_7_a_key_is_not_printed() {
    let key = key(KEY);
    let printed = format!("{key:?} {key:#?}");
    assert_eq!(printed, "an installation key an installation key");
}

#[test]
fn fmt_5_5_the_file_of_a_key_has_64_digits_on_one_line() {
    let digits = "0123456789abcdefABCDEF0123456789".repeat(2);
    let expected = bytes(&digits);
    for file in [
        digits.clone(),
        format!("{digits}\n"),
        format!("{digits}\r\n"),
    ] {
        let read = InstallationKey::of_file(file.as_bytes()).unwrap();
        assert!(read.0.bytes() == expected);
        assert_eq!(
            *read.file(),
            format!("{}\n", digits.to_lowercase()).as_bytes()
        );
    }
    for wrong in [
        String::new(),
        digits.chars().skip(1).collect(),
        format!("{digits}0"),
        format!("{digits}\n\n"),
        format!(" {}", "0".repeat(63)),
        format!("{}\u{e9}", "0".repeat(62)),
        "g".repeat(64),
        format!("+{}", "0".repeat(63)),
    ] {
        assert!(InstallationKey::of_file(wrong.as_bytes()).is_none());
    }
}

/// A storage with a conversation, something of the person, something of the company, and a blob of each one.
fn storage() -> Scratch {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    for (id, owner) in owners() {
        written(&store, id, 0, &owner, SAID);
        kept(&store, id, &owner);
    }
    scratch
}

fn owners() -> [(&'static str, Owner); 3] {
    [
        ("c1", talk()),
        ("words", Owner::Person(ana(None))),
        ("company", Owner::Company),
    ]
}

#[test]
fn sto_3_1_no_file_of_the_storage_holds_a_known_text() {
    let scratch = storage();
    let files = paths(scratch.path());
    assert!(files.len() > 15);
    let known = [SAID.as_bytes(), BLOB, b"said", b"north"];
    for file in files {
        let content = fs::read(scratch.path().join(&file)).unwrap();
        for text in known {
            let is_there = content.windows(text.len()).any(|part| part == text);
            assert!(!is_there, "{file}");
        }
    }
    let store = open_on(scratch.path(), SystemDisk);
    for (id, _) in owners() {
        assert_eq!(said(&store, id).unwrap(), [Some(SAID.to_owned())]);
    }
}

/// The line of the sum, that of who wraps it, and what is closed.
fn parts_of_key(storage: &Path, key: &str) -> (String, Vec<u8>) {
    let object = fs::read(storage.join(key)).unwrap();
    let content = crate::summed::content(&object).unwrap();
    let mut parts = content.splitn(2, |byte| *byte == b'\n');
    let line = String::from_utf8(parts.next().unwrap().to_vec()).unwrap();
    (line, parts.next().unwrap().to_vec())
}

/// The kind of the stream too: elsewhere every closed event is of a conversation.
#[test]
fn fmt_5_2_the_kind_of_the_stream_is_in_what_is_associated() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    let batch = Batch {
        stream: stream("m1"),
        after: known(0),
        owner: Owner::Company,
        room: Room::Common,
        events: events(&[SAID]),
    };
    Store::append(&store, &batch).unwrap();
    let stored = Stored::read(&store, &batch.stream, known(0))
        .unwrap()
        .remove(0);
    let StoredEventBody::Encrypted(body) = stored.body else {
        panic!("it is in clear")
    };
    let (_, closed) = parts_of_key(scratch.path(), "keys/_/company-1798020000");
    let company = "key\0keys/_/company-1798020000\x002026-12-23T10:00:00.000Z";
    let company = key(KEY).0.open(&closed, company.as_bytes()).unwrap();
    let company = Key::of_bytes(&company).unwrap();
    let opens = |associated: &[u8]| company.open(&body.data.bytes(), associated).is_some();
    assert!(opens(b"event\0mission\0m1\x001"));
    assert!(!opens(b"event\0conversation\0m1\x001"));
}

/// Opened here by hand, with each associated data written whole.
#[test]
fn fmt_5_2_the_associated_data_is_that_of_the_rule() {
    let scratch = storage();
    let born = "2026-12-23T10:00:00.000Z";
    let open_key = |path: &str, by: &Key, wrapper: &str| {
        let (line, closed) = parts_of_key(scratch.path(), path);
        assert_eq!(line, format!("{wrapper} {born}"));
        assert_eq!(closed.len(), 12 + 32 + 16);
        let associated = format!("key\0{path}\0{born}");
        Key::of_bytes(&by.open(&closed, associated.as_bytes()).unwrap()).unwrap()
    };
    let installation = key(KEY).0;
    open_key("keys/_/names", &installation, "storage");
    let company = open_key("keys/_/company-1798020000", &installation, "storage");
    let person = open_key("keys/ana/person-1798020000", &installation, "storage");
    let talk = open_key("keys/ana/c1", &person, "keys/ana/person-1798020000");
    let store = open_on(scratch.path(), SystemDisk);
    for (id, key, path) in [
        ("c1", &talk, "keys/ana/c1"),
        ("words", &person, "keys/ana/person-1798020000"),
        ("company", &company, "keys/_/company-1798020000"),
    ] {
        written(&store, id, 1, &owner_of(id), "more");
        let events = Stored::read(&store, &conversation(id), known(0)).unwrap();
        for (event, said) in events.iter().zip([SAID, "more"]) {
            let StoredEventBody::Encrypted(body) = &event.body else {
                panic!("it is in clear")
            };
            assert_eq!(body.key.as_str(), path);
            let associated = format!("event\0conversation\0{id}\0{}", event.n.get());
            let plain = key.open(&body.data.bytes(), associated.as_bytes());
            let expected = format!(r#"{{"said":"{said}"}}"#);
            assert_eq!(*plain.unwrap(), expected.as_bytes());
        }
        let stored = only_blob(scratch.path(), id).1;
        let (line, closed) = stored.split_at(path.len());
        assert_eq!((line, closed[0]), (path.as_bytes(), b'\n'));
        let plain = key.open(&closed[1..], format!("blob\0{path}").as_bytes());
        assert_eq!(*plain.unwrap(), BLOB);
    }
}

fn owner_of(id: &str) -> Owner {
    let mut owners = owners().into_iter();
    owners.find(|(one, _)| *one == id).unwrap().1
}

/// Its path and what is stored.
fn only_blob(storage: &Path, id: &str) -> (String, Vec<u8>) {
    let folder = format!("blobs/conversation/{id}");
    let names = paths(&storage.join(&folder));
    assert_eq!(names.len(), 1);
    let path = format!("{folder}/{}", names[0]);
    let stored = fs::read(storage.join(&path)).unwrap();
    (path, stored)
}

#[test]
fn fmt_5_3_a_blob_in_clear_begins_with_only_a_line_feed() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    let name = kept(&store, "c1", &Owner::Nobody);
    let (path, stored) = only_blob(scratch.path(), "c1");
    assert_eq!(stored, [b"\n", BLOB].concat());
    assert!(path.ends_with(name.as_str()) && name == Hash::of_bytes(&stored));
    let read = blob(&store, "c1", &name).unwrap();
    assert!(read == Some(Content::Readable(BLOB.to_vec())));
}

/// Its name is right, so only its form says it.
#[test]
fn fmt_5_3_a_blob_that_does_not_begin_as_one_is_damaged() {
    for stored in [
        &b"no line"[..],
        b"",
        b"keys/ana\nclosed",
        b"streams/ana/c1\nclosed",
        b"\xff\nclosed",
    ] {
        let scratch = storage();
        let store = open_on(scratch.path(), SystemDisk);
        let name = Hash::of_bytes(stored);
        let place = format!("blobs/conversation/c1/{}", name.as_str());
        fs::write(scratch.path().join(&place), stored).unwrap();
        let read = blob(&store, "c1", &name).map(drop);
        assert_eq!(read, Err(StoreFailure::Damaged(path(&place))));
    }
}

const FIRST: &str = "000000000001";

/// Another number and another stream, with a chain and a line that are right.
#[test]
fn sto_3_3_an_event_in_another_place_does_not_open() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &Owner::Company, SAID);
    written(&store, "c1", 1, &Owner::Company, "more");
    written(&store, "c2", 0, &Owner::Company, "other");
    let body = |id: &str, at: usize| {
        let events = Stored::read(&store, &conversation(id), known(0)).unwrap();
        events[at].body.clone()
    };
    for (id, body) in [
        ("c1", body("c1", 1)),
        ("c1", body("c2", 0)),
        ("c2", body("c1", 0)),
    ] {
        let first = format!("streams/conversation/{id}/{FIRST}");
        let kept = fs::read(scratch.path().join(&first)).unwrap();
        let mut events = Stored::read(&store, &conversation(id), known(0)).unwrap();
        events.truncate(1);
        events[0].body = body;
        let list =
            nucifraga_contracts::Json::List(vec![nucifraga_contracts::Shape::to_json(&events[0])]);
        let elsewhere = Scratch::new();
        drop(open_on(elsewhere.path(), SystemDisk));
        for key in ["names", "company-1798020000"] {
            let key = format!("keys/_/{key}");
            fs::copy(scratch.path().join(&key), elsewhere.path().join(&key)).unwrap();
        }
        let folder = elsewhere.path().join(format!("streams/conversation/{id}"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(FIRST), &kept).unwrap();
        assert!(said(&open_on(elsewhere.path(), SystemDisk), id).is_ok());
        fs::write(folder.join(FIRST), summed(&list.canonical())).unwrap();
        let other = open_on(elsewhere.path(), SystemDisk);
        // The chain and the line are right, so the stream goes on, and only that event is closed.
        written(&other, id, 1, &Owner::Company, "b");
        let expected = [
            Content::Damaged(path("keys/_/company-1798020000")),
            Content::Readable("b".to_owned()),
        ];
        assert!(contents(&other, id).unwrap() == expected);
    }
}

#[test]
fn sto_4_13_nothing_with_a_key_is_written_in_a_stream_that_is_damaged() {
    let scratch = storage();
    let first = format!("streams/conversation/c1/{FIRST}");
    fs::write(scratch.path().join(&first), "half").unwrap();
    let store = open_on(scratch.path(), SystemDisk);
    let damaged = StoreFailure::Damaged(path(&first));
    assert_eq!(append(&store, "c1", 1, &talk(), "b"), Err(damaged.clone()));
    assert_eq!(keep(&store, "c1", &talk()), Err(damaged));
}

#[test]
fn sto_3_3_two_blobs_exchanged_are_found_by_their_name() {
    let scratch = storage();
    let [one, other] = ["c1", "company"].map(|id| only_blob(scratch.path(), id));
    fs::write(scratch.path().join(&one.0), &other.1).unwrap();
    fs::write(scratch.path().join(&other.0), &one.1).unwrap();
    let store = open_on(scratch.path(), SystemDisk);
    for (id, place) in [("c1", one.0), ("company", other.0)] {
        let name = Hash::as_it_came(place.rsplit('/').next().unwrap().to_owned()).unwrap();
        let read = blob(&store, id, &name).map(drop);
        assert_eq!(read, Err(StoreFailure::Damaged(path(&place))));
    }
}

/// Of the first level and below it, with its line right in both.
#[test]
fn sto_3_3_a_key_in_another_path_does_not_open() {
    let scratch = storage();
    let place = |key: &str| scratch.path().join("keys/ana").join(key);
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c2", 0, &Owner::Person(ana(Some("c2"))), SAID);
    drop(store);
    fs::copy(place("c2"), place("c1")).unwrap();
    let company = scratch.path().join("keys/_/company-1798020000");
    fs::copy(company, place("person-1829556000")).unwrap();
    let store = open_on(scratch.path(), SystemDisk);
    let damaged = |key: &str| StoreFailure::Damaged(path(&format!("keys/ana/{key}")));
    assert_eq!(said(&store, "c1"), Err(damaged("c1")));
    assert_eq!(append(&store, "c1", 1, &talk(), "b"), Err(damaged("c1")));
    let own = append(&store, "words", 1, &Owner::Person(ana(None)), "b");
    assert_eq!(own, Err(damaged("person-1829556000")));
    // The rest opens and is written.
    assert_eq!(said(&store, "c2").unwrap(), [Some(SAID.to_owned())]);
    written(&store, "company", 1, &Owner::Company, "b");
}

/// A key that says that it is wrapped by one that is not of the first level, or by itself.
#[test]
fn sto_3_3_a_chain_of_keys_that_turns_is_damaged() {
    let scratch = storage();
    let place = scratch.path().join("keys/ana/c1");
    let (line, closed) = parts_of_key(scratch.path(), "keys/ana/c1");
    let turned = line.replace("keys/ana/person-1798020000", "keys/ana/c1");
    fs::write(
        &place,
        summed(&[turned.as_bytes(), b"\n", &closed].concat()),
    )
    .unwrap();
    let store = open_on(scratch.path(), SystemDisk);
    let damaged = StoreFailure::Damaged(path("keys/ana/c1"));
    assert_eq!(said(&store, "c1"), Err(damaged));
}

#[test]
fn fmt_5_8_the_seconds_of_an_instant_are_counted_from_1970() {
    for (text, expected) in [
        ("1970-01-01T00:00:00.000", 0),
        ("1970-01-01T00:00:01.999", 1),
        ("1972-03-01T00:00:00.000", 68_256_000),
        ("2000-02-29T23:59:59.000", 951_868_799),
        ("2001-09-09T01:46:40.000", 1_000_000_000),
        ("2026-12-23T10:00:00.000", 1_798_020_000),
        ("2100-03-01T00:00:00.000", 4_107_542_400),
        ("9999-12-31T23:59:59.999", 253_402_300_799),
    ] {
        let instant = UtcInstant::ours(&format!("{text}Z")).unwrap();
        assert_eq!(crate::keys::second_of(&instant), expected, "{text}");
    }
}

#[test]
fn sto_3_2_a_key_is_used_for_a_year_and_not_if_it_was_born_more_than_a_day_ahead() {
    let is_of_now = |born: &str, now: &str| {
        let [born, now] = [born, now].map(|text| UtcInstant::ours(&format!("{text}:00.000Z")));
        crate::keys::is_of_now(&born.unwrap(), &now.unwrap())
    };
    for (born, now, expected) in [
        ("2026-12-23T10:00", "2026-12-23T10:00", true),
        ("2026-12-23T10:00", "2027-12-23T09:59", true),
        ("2026-12-23T10:00", "2027-12-23T10:00", false),
        ("2026-12-23T10:00", "2028-01-01T10:00", false),
        ("2028-02-29T10:00", "2029-02-28T10:00", true),
        ("2028-02-29T10:00", "2029-03-01T10:00", false),
        // A clock that went back, up to a day: of the same month, of the next one and of the next year.
        ("2026-12-23T10:00", "2026-12-22T10:00", true),
        ("2026-12-23T10:01", "2026-12-22T10:00", false),
        ("2027-03-01T10:00", "2027-02-28T10:00", true),
        ("2027-03-01T10:01", "2027-02-28T10:00", false),
        ("2028-02-29T10:01", "2028-02-28T10:00", false),
        ("2028-03-01T10:00", "2028-02-28T10:00", false),
        ("2027-01-01T10:00", "2026-12-31T10:00", true),
        ("2027-01-01T10:01", "2026-12-31T10:00", false),
        ("9998-01-01T10:00", "2026-12-23T10:00", false),
        ("9999-01-01T10:00", "9999-12-31T10:00", true),
    ] {
        assert_eq!(is_of_now(born, now), expected, "{born} {now}");
    }
}

/// Longer than what a closed body admits, which is more than an event does.
#[test]
fn fmt_3_2_an_event_that_is_too_large_once_closed_is_not_written() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    for length in [800_000, 1_200_000] {
        let long = "a".repeat(length);
        let answer = append(&store, "c1", 0, &talk(), &long);
        assert_eq!(answer, Err(StoreFailure::TooLarge));
    }
    written(&store, "c1", 0, &talk(), &"a".repeat(700_000));
}
