//! Events of an earlier version (STO-4.5).

use std::fs;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{StoredEventBody, StoredEventBodyClear};
use nucifraga_contracts::{Json, Object, Refusal, Whole};

use super::invented::{Scratch, open, read, written};
use crate::{Conversion, convert};

/// It is said twice, or with a name that has more words.
fn renamed(
    from: &str,
    to: &str,
    body: &StoredEventBodyClear,
) -> Result<StoredEventBodyClear, Refusal> {
    let Some(value) = body.object().get(from) else {
        return Err(Refusal::NotJson);
    };
    let member = (to.to_owned(), value.clone());
    StoredEventBodyClear::new(Object::new(vec![member]).unwrap())
}

fn conversions() -> [Conversion; 3] {
    let conversion = |kind, [from, to]: [i64; 2], convert| Conversion {
        kind,
        from: Whole::new(from).unwrap(),
        to: Whole::new(to).unwrap(),
        convert,
    };
    [
        conversion(StreamKind::Mission, [2, 3], |body| {
            renamed("text", "words", &body)
        }),
        conversion(StreamKind::Mission, [1, 2], |body| {
            renamed("said", "text", &body)
        }),
        conversion(StreamKind::Audit, [1, 2], |_| Err(Refusal::NotJson)),
    ]
}

#[test]
fn sto_4_5_an_event_of_an_earlier_version_is_converted_when_read_and_its_bytes_stay() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["a"]);
    let path = scratch.path().join("streams/mission/m1/000000000001");
    let stored = fs::read(&path).unwrap();
    let event = read(&directory, "m1").unwrap().remove(0);
    let StoredEventBody::Clear(body) = event.body else {
        panic!("it is in clear")
    };
    let converted = convert(
        &conversions(),
        event.kind,
        event.schema_version,
        body.clone(),
    );
    let (version, said) = converted.unwrap();
    assert_eq!(version.get(), 3);
    assert!(said.object().get("words") == Some(&Json::Text("a".to_owned())));
    assert_eq!(fs::read(&path).unwrap(), stored);
    let (kind, version) = (StreamKind::Work, event.schema_version);
    let of_another_kind = convert(&conversions(), kind, version, body.clone());
    assert!(of_another_kind == Ok((version, body)));
}

#[test]
fn sto_4_5_a_body_that_is_not_of_its_version_is_refused() {
    let body = StoredEventBodyClear::new(Object::default()).unwrap();
    let version = Whole::new(1).unwrap();
    let converted = convert(&conversions(), StreamKind::Mission, version, body);
    assert!(converted == Err(Refusal::NotJson));
}
