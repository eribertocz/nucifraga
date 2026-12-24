//! Two programs that were written apart from the rules open what the other one writes (FMT-3, case 12). In the folder `kept`
//! there is what `models/formats_write.py` wrote, with keys that open nothing else, and what this code writes, which
//! `node models/formats_read.js crates/nucifraga-store/src/tests/kept/ours/storage` opens.

use std::fs;
use std::path::{Path, PathBuf};

use aws_lc_rs::hmac;
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};
use nucifraga_contracts::form::Base64url;
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Hash, Identifier, Json, List, Shape, Text, Whole, hash};
use nucifraga_ports::doubles::{CountedRandomness, FixedClock};
use nucifraga_ports::{
    Appended, Batch, Blob, Content, Kept, Known, NewEvent, Owner, PersonalKey, Room, Store,
    StreamName,
};

use super::invented::{KEY, Scratch, Stored, instant, key, paths};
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
    let settings = Settings {
        path: storage.to_owned(),
        replica: Identifier::ours("r1").unwrap(),
        key,
        reserve: NONE,
    };
    let outside = Outside {
        disk: Box::new(SystemDisk),
        clock: Box::new(FixedClock::at(instant(TODAY))),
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
        Content::Destroyed => panic!("its key is there"),
    });
    bodies.collect()
}

fn text<'a>(body: &'a StoredEventBodyClear, name: &str) -> &'a str {
    match body.object().get(name) {
        Some(Json::Text(text)) => text,
        _ => panic!("it has no {name}"),
    }
}

#[test]
fn fmt_5_1_the_storage_that_the_model_wrote_opens() {
    let kept = place_of("model");
    let scratch = Scratch::new();
    for path in paths(&kept) {
        let copy = scratch.path().join(&path);
        fs::create_dir_all(copy.parent().unwrap()).unwrap();
        fs::copy(kept.join(&path), copy).unwrap();
    }
    let storage = scratch.path().join("storage");
    // The model writes only what its reader needs, and every storage has these two.
    let mine = Scratch::new();
    let file = fs::read(scratch.path().join("outside.storage.key")).unwrap();
    let key = || InstallationKey::of_file(&file).unwrap();
    drop(open(mine.path(), key()).unwrap());
    for missing in ["installation", "keys/_/company-1"] {
        assert!(!storage.join(missing).exists());
        fs::copy(mine.path().join(missing), storage.join(missing)).unwrap();
    }
    let store = open(&storage, key()).unwrap();
    let talk = bodies(&store, &stream(StreamKind::Conversation, "c1"));
    let said: Vec<&str> = talk.iter().map(|body| text(body, "text")).collect();
    assert_eq!(said, ["¿Por qué bajó el norte?", "Por falta de stock"]);
    let mandate = bodies(&store, &stream(StreamKind::Mandate, "d1"));
    assert_eq!(text(&mandate[1], "state"), "ended");
    let seals = stream(StreamKind::Seals, "_");
    let seal = bodies(&store, &seals).remove(0);
    let heads = Hash::as_it_came(text(&seal, "heads_blob").to_owned()).unwrap();
    let Some(Content::Readable(index)) = Store::blob(&store, &seals, &heads).unwrap() else {
        panic!("the seal names it")
    };
    assert!(index.starts_with(br#"{"contract":"nucifraga.heads_index""#));
}

/// The hash of FMT-2.1, by hand, of a document that has no type yet.
fn hash_of(contract: &str, document: &StoredEventBodyClear) -> Hash {
    let canonical = document.to_json().canonical();
    Hash::of_bytes(&[contract.as_bytes(), b"\x001\0", &canonical].concat())
}

fn document(text: &str) -> StoredEventBodyClear {
    StoredEventBodyClear::read(text.as_bytes()).unwrap()
}

/// Writes the first batch of a stream.
fn write(store: &Directory, stream: &StreamName, owner: Owner, bodies: &[String]) {
    let events = bodies.iter().map(|body| NewEvent {
        schema_version: Whole::new(1).unwrap(),
        body: document(body),
    });
    let batch = Batch {
        stream: stream.clone(),
        after: Known::Nothing,
        owner,
        room: Room::Common,
        events: List::new(events.collect()).unwrap(),
    };
    let answer = Store::append(store, &batch).unwrap();
    assert!(matches!(answer, Appended::Written(_)));
}

/// The kind, the identifier, the last number and the hash of the last event.
fn head(store: &Directory, name: &StreamName) -> String {
    let events = Stored::read(store, name, Known::Nothing).unwrap();
    let last = events.last().unwrap();
    let (kind, id) = (nucifraga_contracts::Word::word(name.kind), name.id.as_str());
    let (n, hash) = (last.n.get(), hash(last));
    format!(
        r#"{{"hash":"{}","id":"{id}","kind":"{kind}","n":{n}}}"#,
        hash.as_str()
    )
}

/// Keeps a document in clear: its hash and the name of its blob.
fn kept(store: &Directory, contract: &str, text: &str) -> [String; 2] {
    let document = document(text);
    let kept = Store::keep(
        store,
        Blob {
            stream: &stream(StreamKind::Seals, "_"),
            owner: &Owner::Nobody,
            room: Room::Common,
            content: &document.to_json().canonical(),
        },
    );
    let Kept::As(name) = kept.unwrap() else {
        panic!("it has no key")
    };
    [hash_of(contract, &document), name].map(|hash| hash.as_str().to_owned())
}

/// The same that the model writes, with this code.
fn write_ours(folder: &Path) {
    let storage = folder.join("storage");
    let store = open(&storage, key(KEY)).unwrap();
    fs::write(folder.join("outside.storage.key"), &*key(KEY).file()).unwrap();
    let names = {
        let path = crate::layout::key("keys/_", "names").unwrap();
        store
            .key_to_open(&mut store.state(), &path)
            .unwrap()
            .unwrap()
    };
    let names = hmac::Key::new(hmac::HMAC_SHA256, names.key.bytes());
    let person = hmac::sign(&names, b"https://id.example.com\0ana");
    let person: String = person
        .as_ref()
        .iter()
        .take(16)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let talk = Owner::Person(PersonalKey {
        person: Identifier::ours(&person).unwrap(),
        thing: Some(Identifier::ours("c1").unwrap()),
    });
    let said = ["¿Por qué bajó el norte?", "Por falta de stock"];
    let said = said.map(|text| format!(r#"{{"text":"{text}"}}"#));
    write(&store, &stream(StreamKind::Conversation, "c1"), talk, &said);
    let authority = stream(StreamKind::Authority, "_");
    write(
        &store,
        &authority,
        Owner::Nobody,
        &[format!(r#"{{"accepted":"{person}"}}"#)],
    );
    let mandate = stream(StreamKind::Mandate, "d1");
    let states = ["active", "ended"].map(|state| format!(r#"{{"state":"{state}"}}"#));
    write(&store, &mandate, Owner::Nobody, &states);

    let [part, part_blob] = kept(
        &store,
        "nucifraga.heads",
        &format!(
            r#"{{"contract":"nucifraga.heads","contract_version":"1.0.0","heads":[{}]}}"#,
            head(&store, &mandate)
        ),
    );
    let place = Hash::of_bytes(b"mandate\0d1")
        .as_str()
        .get(..2)
        .unwrap()
        .to_owned();
    let [index, index_blob] = kept(
        &store,
        "nucifraga.heads_index",
        &format!(
            r#"{{"contract":"nucifraga.heads_index","contract_version":"1.0.0","parts":{{"{place}":{{"blob":"{part_blob}","hash":"{part}"}}}}}}"#
        ),
    );
    let seal = format!(
        r#""at":"{TODAY}","authority":{},"contract":"nucifraga.seal","contract_version":"1.0.0","heads":"{index}","heads_blob":"{index_blob}","installation":"i1","number":1,"passkey_existed":true,"removals":[],"seal_before":null"#,
        head(&store, &authority)
    );
    let signer = Ed25519KeyPair::from_seed_unchecked(&[KEY; 32]).unwrap();
    let base64 = |bytes: &[u8]| {
        let text = Text::<Base64url, 1, 200>::of_bytes(bytes).unwrap();
        text.as_str().to_owned()
    };
    let public = base64(signer.public_key().as_ref());
    fs::write(folder.join("outside.audit.pub"), public).unwrap();
    let digits = hash_of("nucifraga.seal", &document(&format!("{{{seal}}}")));
    let bytes = digits.as_str().as_bytes().chunks(2);
    let bytes: Vec<u8> = bytes
        .map(|two| u8::from_str_radix(std::str::from_utf8(two).unwrap(), 16).unwrap())
        .collect();
    let value = base64(signer.sign(&bytes).as_ref());
    let signed =
        format!(r#"{{{seal},"signatures":[{{"alg":"EdDSA","kid":"k1","value":"{value}"}}]}}"#);
    write(
        &store,
        &stream(StreamKind::Seals, "_"),
        Owner::Nobody,
        &[signed],
    );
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
