//! The limits of a batch (FMT-3.2) and the chain of its events (FMT-3.3).

use std::fs;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{
    StoredEvent, StoredEventBody, StoredEventBodyClear,
};
use nucifraga_contracts::{Hash, Identifier, List, Shape, UtcInstant};
use nucifraga_ports::{Appended, EventNumber, Known, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{
    Scratch, Stored, append, events, known, open, open_on, read, stream, written,
};
use crate::batch::{self, End, Signature};
use crate::summed::summed;

const FOLDER: &str = "streams/mission/m1";

#[test]
fn fmt_3_2_of_two_batches_of_different_length_from_the_same_end_only_one_exists() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["a"]);
    written(&directory, "m1", 1, &["b", "c"]);
    assert_eq!(
        append(&directory, "m1", 1, &["d"]),
        Ok(Appended::EndsElsewhere)
    );
    assert_eq!(
        fs::read_dir(scratch.path().join(FOLDER)).unwrap().count(),
        2
    );
}

/// Although the one that wins was not seen: the name is taken on the disk itself.
#[test]
fn fmt_3_2_the_disk_decides_between_two_that_read_the_same_end() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["a"]);
    let elsewhere = Scratch::new();
    let other = open(elsewhere.path()).unwrap();
    written(&other, "m1", 0, &["a"]);
    written(&other, "m1", 1, &["b", "c"]);
    let second = format!("{FOLDER}/000000000002");
    fs::copy(elsewhere.path().join(&second), scratch.path().join(&second)).unwrap();
    assert_eq!(
        append(&directory, "m1", 1, &["d"]),
        Ok(Appended::EndsElsewhere)
    );
    written(&directory, "m1", 3, &["e"]);
    assert_eq!(read(&directory, "m1").unwrap().len(), 4);
}

fn signature() -> Signature {
    Signature {
        at: UtcInstant::ours("2026-12-23T10:00:00.000Z").unwrap(),
        replica: Identifier::ours("r1").unwrap(),
    }
}

fn clear(_: EventNumber, body: &StoredEventBodyClear) -> Result<StoredEventBody, StoreFailure> {
    Ok(StoredEventBody::Clear(body.clone()))
}

/// The object of a batch as the writer makes it, and if it refuses, as it would be.
fn object(texts: &[&str]) -> (Result<Vec<u8>, StoreFailure>, Vec<u8>) {
    let start = End {
        last: Known::Nothing,
        hash: stream("m1").previous_of_first(None).unwrap(),
    };
    let mut end = start.clone();
    let mut stored: Vec<StoredEvent> = Vec::new();
    for text in texts {
        // One by one, with little inside, because the writer would refuse them.
        let made = batch::write(
            StreamKind::Mission,
            &end,
            &events(&["-"]),
            &signature(),
            clear,
        )
        .unwrap();
        let mut event = batch::read(StreamKind::Mission, &made.object)
            .unwrap()
            .remove(0);
        event.body = StoredEventBody::Clear(super::invented::event(text).body);
        event.previous = end.hash;
        end = End {
            last: made.end.last,
            hash: nucifraga_contracts::hash(&event),
        };
        stored.push(event);
    }
    let list = nucifraga_contracts::Json::List(stored.iter().map(Shape::to_json).collect());
    let writer = List::new(
        texts
            .iter()
            .map(|text| super::invented::event(text))
            .collect(),
    );
    let written = writer
        .map_err(|_| StoreFailure::TooLarge)
        .and_then(|events| {
            batch::write(StreamKind::Mission, &start, &events, &signature(), clear)
                .map(|made| made.object)
        });
    (written, summed(&list.canonical()))
}

/// Whether the writer and the reader take it, which is the same for both.
fn is_taken(texts: &[&str]) -> bool {
    let (written, object) = object(texts);
    let read = batch::read(StreamKind::Mission, &object);
    assert_eq!(written.is_ok(), read.is_some());
    if let Ok(written) = written {
        assert!(written == object);
    }
    read.is_some()
}

#[test]
fn fmt_3_2_a_batch_has_at_most_500_events() {
    assert!(is_taken(&["a"; 500]));
    assert!(!is_taken(&["a"; 501]));
}

/// Texts with which the object has exactly this length.
fn texts_of(length: usize, count: usize) -> Vec<String> {
    let empty = vec![""; count];
    let around = object(&empty).1.len();
    let said = length.checked_sub(around).unwrap();
    let each = said.checked_div(count).unwrap();
    let mut texts = vec!["a".repeat(each); count];
    let rest = said.checked_rem(count).unwrap();
    texts[0].push_str(&"a".repeat(rest));
    texts
}

#[test]
fn fmt_3_2_a_batch_has_at_most_8_mib_with_its_line() {
    for (length, taken) in [(8 << 20, true), ((8 << 20) + 1, false)] {
        let texts = texts_of(length, 10);
        let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
        assert_eq!(object(&texts).1.len(), length);
        assert_eq!(is_taken(&texts), taken);
    }
}

#[test]
fn fmt_3_2_an_event_has_at_most_1_mib_as_it_is_stored() {
    // The line and the signs of the list.
    let around = 65 + 2;
    for (length, taken) in [(1 << 20, true), ((1 << 20) + 1, false)] {
        let texts = texts_of(length + around, 1);
        assert_eq!(is_taken(&[&texts[0]]), taken);
    }
}

/// It is not read to know it.
#[test]
fn fmt_3_2_a_file_longer_than_any_batch_is_damaged() {
    let scratch = Scratch::new();
    let path = format!("{FOLDER}/000000000001");
    written(&open(scratch.path()).unwrap(), "m1", 0, &["a"]);
    for (length, is_read) in [(8 << 20, true), ((8 << 20) + 1, false)] {
        fs::write(scratch.path().join(&path), vec![b'a'; length]).unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        let damaged = StoreFailure::Damaged(crate::layout::path(&path));
        assert_eq!(read(&directory, "m1"), Err(damaged));
        assert_eq!(disk.bytes_read() >= length, is_read);
    }
}

/// A long stream comes in several answers, and each one follows the one before it.
#[test]
fn fmt_3_2_a_long_stream_is_read_by_parts() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    let long = "a".repeat(1_000_000);
    for after in 0..12 {
        written(&directory, "m1", after, &[&long]);
    }
    let first = directory.read(&stream("m1"), known(0)).unwrap();
    assert_eq!(first.len(), 9);
    assert_eq!(read(&directory, "m1").unwrap().len(), 12);
}

/// The bytes of each hash are joined here by hand (FMT-2.1).
#[test]
fn fmt_3_3_the_first_event_follows_the_document_of_the_rule() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["a", "b"]);
    written(&directory, "m1", 2, &["c"]);
    let events = read(&directory, "m1").unwrap();
    let start = r#"{"contract":"nucifraga.stream_start","contract_version":"1.0.0","id":"m1","kind":"mission"}"#;
    let mut previous = Hash::of_bytes(format!("nucifraga.stream_start\x001\0{start}").as_bytes());
    for event in &events {
        assert!(event.previous == previous);
        let canonical = event.to_json().canonical();
        previous = Hash::of_bytes(&[b"nucifraga.stored_event\x001\0", &canonical[..]].concat());
    }
}

/// The line of the batch is made again, so only the chain can find it. In the last event nothing can, until the seals.
#[test]
fn fmt_3_3_an_event_exchanged_for_another_is_found_in_the_next_one() {
    let (one, other) = (Scratch::new(), Scratch::new());
    for (scratch, text) in [(&one, "said"), (&other, "never said")] {
        let directory = open(scratch.path()).unwrap();
        written(&directory, "m1", 0, &["a"]);
        written(&directory, "m1", 1, &[text]);
        written(&directory, "m1", 2, &["c", "d"]);
    }
    let path = |number: i64| format!("{FOLDER}/{number:012}");
    for (exchanged, found_in) in [(2, Some(3)), (3, Some(3))] {
        let kept = fs::read(one.path().join(path(exchanged))).unwrap();
        fs::copy(
            other.path().join(path(exchanged)),
            one.path().join(path(exchanged)),
        )
        .unwrap();
        let directory = open(one.path()).unwrap();
        let damaged =
            found_in.map(|number| StoreFailure::Damaged(crate::layout::path(&path(number))));
        assert_eq!(read(&directory, "m1").err(), damaged, "{exchanged}");
        fs::write(one.path().join(path(exchanged)), kept).unwrap();
    }
}

#[test]
fn fmt_3_3_inside_a_batch_each_event_follows_the_one_before_it() {
    let scratch = Scratch::new();
    written(&open(scratch.path()).unwrap(), "m1", 0, &["a", "b", "c"]);
    let path = format!("{FOLDER}/000000000001");
    let object = fs::read(scratch.path().join(&path)).unwrap();
    let text = String::from_utf8(object[65..].to_vec()).unwrap();
    for changed in [
        text.replace(r#""said":"a""#, r#""said":"x""#),
        text.replace(r#""n":2"#, r#""n":4"#),
        text.replace(r#""n":3"#, r#""n":4"#),
        of_another_kind(&text),
        text.replace("},{", "}, {"),
    ] {
        assert_ne!(changed, text);
        fs::write(scratch.path().join(&path), summed(changed.as_bytes())).unwrap();
        let damaged = StoreFailure::Damaged(crate::layout::path(&path));
        assert_eq!(read(&open(scratch.path()).unwrap(), "m1"), Err(damaged));
    }
}

/// Only the last event, which no other one follows.
fn of_another_kind(batch: &str) -> String {
    let (before, after) = batch.rsplit_once("mission").unwrap();
    format!("{before}watch{after}")
}
