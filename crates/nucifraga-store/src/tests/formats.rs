//! Two programs that were written apart from the rules open what the other one writes (FMT-3, case 12). In the folder `kept`
//! there is what `models/formats_write.py` wrote, with keys that open nothing else, and what this code writes, which
//! `node models/formats_read.js crates/nucifraga-store/src/tests/kept/ours/storage` opens.

use std::fs;
use std::path::{Path, PathBuf};

use aws_lc_rs::hmac;
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Hash, Identifier, Json, List, Whole};
use nucifraga_ports::doubles::{CountedRandomness, FixedClock};
use nucifraga_ports::{
    Appended, Batch, Blob, Content, Kept, Known, NewEvent, Owner, PersonalKey, Room, Store,
    StreamName,
};

use super::invented::{KEY, Scratch, instant, key, paths};
use super::owned::TODAY;
use crate::cipher::InstallationKey;
use crate::{Directory, OpenFailure, Outside, ReserveSize, Settings, SystemDisk};

const NONE: ReserveSize = ReserveSize {
    bytes: 0,
    files: 0,
    last_files: 0,
    last_bytes: 0,
};

fn place_of(storage: &str) -> PathBuf {
    let kept = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/kept");
    kept.join(storage)
}

fn open(storage: &Path, key: InstallationKey) -> Result<Directory, OpenFailure> {
    open_at(storage, key, TODAY)
}

fn open_at(storage: &Path, key: InstallationKey, now: &str) -> Result<Directory, OpenFailure> {
    let settings = Settings {
        path: storage.to_owned(),
        replica: Identifier::ours("r1").unwrap(),
        key,
        reserve: NONE,
    };
    let outside = Outside {
        disk: Box::new(SystemDisk),
        clock: Box::new(FixedClock::at(instant(now))),
        // The same bytes in every run, so what is written is always the same.
        randomness: Box::new(CountedRandomness::default()),
    };
    Directory::open(settings, outside).map(|opened| opened.directory)
}

fn stream(kind: StreamKind, id: &str) -> StreamName {
    let id = Identifier::ours(id).unwrap();
    StreamName { kind, id }
}

/// What each event of a stream says.
fn bodies(store: &Directory, stream: &StreamName) -> Vec<StoredEventBodyClear> {
    let events = Store::read(store, stream, Known::Nothing)
        .unwrap()
        .into_iter();
    let bodies = events.map(|event| match event.body {
        Content::Readable(body) => body,
        _ => panic!("its key is there"),
    });
    bodies.collect()
}

fn text<'a>(body: &'a StoredEventBodyClear, name: &str) -> &'a str {
    match body.object().get(name) {
        Some(Json::Text(text)) => text,
        _ => panic!("it has no {name}"),
    }
}

/// What the model wrote, opened by this code.
fn open_model(scratch: &Scratch) -> Directory {
    let kept = place_of("model");
    for path in paths(&kept) {
        let copy = scratch.path().join(&path);
        fs::create_dir_all(copy.parent().unwrap()).unwrap();
        fs::copy(kept.join(&path), copy).unwrap();
    }
    let storage = scratch.path().join("storage");
    let file = fs::read(kept.join("outside.storage.key")).unwrap();
    let key = || InstallationKey::of_file(&file).unwrap();
    // The model writes only what its reader needs, and every storage has these two.
    let mine = Scratch::new();
    drop(open(mine.path(), key()).unwrap());
    for missing in ["installation", "keys/_/company-1798020000"] {
        assert!(!storage.join(missing).exists());
        fs::copy(mine.path().join(missing), storage.join(missing)).unwrap();
    }
    open(&storage, key()).unwrap()
}

fn talk() -> StreamName {
    stream(StreamKind::Conversation, "c1")
}

fn seals() -> StreamName {
    stream(StreamKind::Seals, "_")
}

/// The blobs that the seals name.
fn blobs(model: &Directory) -> Vec<(Hash, Vec<u8>)> {
    let names = paths(&place_of("model/storage/blobs/seals/_")).into_iter();
    let blobs = names.map(|name| {
        let name = Hash::as_it_came(name).unwrap();
        match Store::blob(model, &seals(), &name).unwrap() {
            Some(Content::Readable(content)) => (name, content),
            other => panic!("{other:?}"),
        }
    });
    blobs.collect()
}

#[test]
fn fmt_5_1_the_storage_that_the_model_wrote_opens() {
    let scratch = Scratch::new();
    let store = open_model(&scratch);
    let said = bodies(&store, &talk());
    let said: Vec<&str> = said.iter().map(|body| text(body, "text")).collect();
    assert_eq!(said, ["¿Por qué bajó el norte?", "Por falta de stock"]);
    let mandate = bodies(&store, &stream(StreamKind::Mandate, "d1"));
    assert_eq!(text(&mandate[1], "state"), "ended");
    let seal = bodies(&store, &seals()).remove(0);
    let blobs = blobs(&store);
    assert_eq!(blobs.len(), 2);
    let named = text(&seal, "heads_blob");
    assert!(blobs.iter().any(|(name, _)| name.as_str() == named));
}

/// Writes with this code what the model wrote: with other keys, and so with another name for the person.
fn write_ours(folder: &Path) {
    let scratch = Scratch::new();
    let model = open_model(&scratch);
    fs::create_dir_all(folder).unwrap();
    // The reader looks for the key `person-1`, which is that of whoever writes in the first second of all (FMT-5.8).
    let first = "1970-01-01T00:00:01.000Z";
    let mut store = open_at(&folder.join("storage"), key(KEY), first).unwrap();
    fs::write(folder.join("outside.storage.key"), &*key(KEY).file()).unwrap();
    // Of the seals, which are signed there.
    let public = place_of("model").join("outside.audit.pub");
    fs::copy(public, folder.join("outside.audit.pub")).unwrap();
    let hers = PersonalKey::new(ana_as_named_by(&store), Some(talk().id));
    let owner = Owner::Person(hers.unwrap());
    for (stream, owner) in [
        (talk(), owner),
        (stream(StreamKind::Authority, "_"), Owner::Nobody),
        (stream(StreamKind::Mandate, "d1"), Owner::Nobody),
        (seals(), Owner::Nobody),
    ] {
        let events = bodies(&model, &stream).into_iter().map(|body| NewEvent {
            schema_version: Whole::new(1).unwrap(),
            body,
        });
        if owner == Owner::Nobody {
            // The seals name the hashes of these, and so their instant.
            drop(store);
            store = open(&folder.join("storage"), key(KEY)).unwrap();
        }
        let batch = Batch {
            stream,
            after: Known::Nothing,
            owner,
            room: Room::Common,
            events: List::new(events.collect()).unwrap(),
        };
        let answer = Store::append(&store, &batch).unwrap();
        assert!(matches!(answer, Appended::Written(_)));
    }
    for (name, content) in blobs(&model) {
        let blob = Blob {
            stream: &seals(),
            owner: &Owner::Nobody,
            room: Room::Common,
            content: &content,
        };
        assert_eq!(Store::keep(&store, blob), Ok(Kept::As(name)));
    }
}

/// The person of the model, with the key `names` of this storage (FMT-3.1).
fn ana_as_named_by(store: &Directory) -> Identifier {
    let path = crate::layout::key("keys/_", "names").unwrap();
    let Content::Readable(names) = store.key_to_open(&mut store.state(), &path).unwrap() else {
        panic!("every storage has it")
    };
    let names = hmac::Key::new(hmac::HMAC_SHA256, names.key.bytes());
    let person = hmac::sign(&names, b"https://id.example.com\0ana");
    let digits = person.as_ref().iter().take(16);
    let digits: String = digits.map(|byte| format!("{byte:02x}")).collect();
    Identifier::ours(&digits).unwrap()
}

/// So whatever changes in what is written is seen, and is opened again with the reader of the model.
#[test]
fn fmt_5_1_what_this_code_writes_is_what_the_reader_of_the_model_opened() {
    let scratch = Scratch::new();
    write_ours(scratch.path());
    let kept = place_of("ours");
    assert_eq!(paths(scratch.path()), paths(&kept));
    for path in paths(&kept) {
        let [written, kept] = [scratch.path(), &kept].map(|folder| fs::read(folder.join(&path)));
        assert_eq!(written.unwrap(), kept.unwrap(), "{path}");
    }
}
