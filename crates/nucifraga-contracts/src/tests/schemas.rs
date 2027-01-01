//! The types against the schemas from which they were generated, with a validator that is only for tests.

use serde_json::{Value, json};

use super::altered::{Alterations, places};
use crate::form::{
    BackupPath, Base64url, Bytes, Digest, ErrorCode, Form, FunctionName, Identifier, KeyPath,
    ModuleName, Moment, Month, ObjectPath, Release, StoragePath, StreamPath, TwoDigits, Uuid,
    Version,
};
use crate::types::{
    audit_checkpoint_1::AuditCheckpoint,
    audit_record_1::AuditRecord,
    audit_start_1::AuditStart,
    backup_1::Backup,
    error_1::Error,
    functions_1::Functions,
    heads_1::Heads,
    heads_index_1::HeadsIndex,
    keys_1::Keys,
    outside_seal_1::OutsideSeal,
    report_1::Report,
    restore_1::Restore,
    seal_1::Seal,
    stored_event_1::{StoredEvent, StoredEventBody, StoredEventBodyClear},
    stream_start_1::StreamStart,
    work_1::Work,
};
use crate::{Contract, Json, List, Refusal, Shape, hash};

/// Reads a document in its type, and writes it again.
type Through = fn(&[u8]) -> Result<Vec<u8>, Refusal>;

const TYPES: [(&str, Through); 16] = [
    ("module.functions-1", through::<Functions>),
    ("nucifraga.audit_checkpoint-1", through::<AuditCheckpoint>),
    ("nucifraga.audit_record-1", through::<AuditRecord>),
    ("nucifraga.audit_start-1", through::<AuditStart>),
    ("nucifraga.backup-1", through::<Backup>),
    ("nucifraga.error-1", through::<Error>),
    ("nucifraga.heads-1", through::<Heads>),
    ("nucifraga.heads_index-1", through::<HeadsIndex>),
    ("nucifraga.keys-1", through::<Keys>),
    ("nucifraga.outside_seal-1", through::<OutsideSeal>),
    ("nucifraga.report-1", through::<Report>),
    ("nucifraga.restore-1", through::<Restore>),
    ("nucifraga.seal-1", through::<Seal>),
    ("nucifraga.stored_event-1", through::<StoredEvent>),
    ("nucifraga.stream_start-1", through::<StreamStart>),
    ("nucifraga.work-1", through::<Work>),
];

/// How many texts are compared with each pattern.
const TEXTS: usize = 20_000;

/// How many altered documents of each contract are compared.
const ALTERED: usize = 4_000;

fn through<T: Shape>(bytes: &[u8]) -> Result<Vec<u8>, Refusal> {
    T::read(bytes).map(|document| document.to_json().canonical())
}

/// The schemas from which the types were generated, with their examples. `cargo xtask types` writes it, and the tests
/// do not read `contracts/`, because there a schema changes first, alone, and the types come after (FLU-1.2).
const SOURCES: &str = include_str!("contracts.json");

/// What `contracts/` had of one of them: its `schema`, and its `valid` and `invalid` examples by their name.
fn source(contract: &str) -> Value {
    let mut sources: Value = serde_json::from_str(SOURCES).unwrap();
    sources[contract].take()
}

fn examples(contract: &str, kind: &str) -> Vec<(String, Value)> {
    let mut source = source(contract);
    let examples = source[kind].as_object_mut().map(std::mem::take).unwrap();
    assert!(!examples.is_empty(), "{contract} has no {kind} example");
    examples.into_iter().collect()
}

fn bytes(document: &Value) -> Vec<u8> {
    serde_json::to_vec(document).unwrap()
}

fn parse(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

#[test]
fn con_1_3_every_type_is_proved() {
    let sources: serde_json::Map<String, Value> = serde_json::from_str(SOURCES).unwrap();
    let types = TYPES.map(|(contract, _)| contract);
    assert!(sources.keys().eq(types.iter()), "{:?}", sources.keys());
}

#[test]
fn con_1_3_every_valid_example_is_read_and_written_the_same() {
    for (contract, through) in TYPES {
        for (name, document) in examples(contract, "valid") {
            let written = through(&bytes(&document)).unwrap();
            assert_eq!(parse(&written), document, "{contract}, {name}");
        }
    }
}

#[test]
fn con_1_3_every_invalid_example_is_refused_where_it_says() {
    for (contract, through) in TYPES {
        for (name, example) in examples(contract, "invalid") {
            let Err(Refusal::OutOfSchema { at, keyword }) = through(&bytes(&example["document"]))
            else {
                panic!("{contract}, {name} is accepted")
            };
            let refusal = json!({"at": at, "keyword": keyword});
            assert_eq!(refusal, example["expected"], "{contract}, {name}");
        }
    }
}

/// Whether a form admits a text.
type Admits = fn(&str) -> bool;

/// Each pattern of the schemas, with the form that says the same in the code.
const FORMS: [(&str, Admits); 19] = [
    ("^[0-9a-f]{64}$", Digest::admits),
    (
        "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]\\.[0-9]{3}Z$",
        Moment::admits,
    ),
    (
        "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
        Uuid::admits,
    ),
    (
        "^(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$",
        Version::admits,
    ),
    (
        "^1\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$",
        Release::<1>::admits,
    ),
    (
        "^(?!(con|prn|aux|nul|(com|lpt)[0-9])$)[a-z0-9_-]{1,64}$",
        Identifier::admits,
    ),
    ("^NUC_[A-Z]+(_[A-Z0-9]+)+$", ErrorCode::admits),
    ("^[A-Za-z0-9_-]+$", Base64url::admits),
    ("^[a-z][a-z0-9-]{0,31}$", ModuleName::admits),
    (
        "^[a-z][a-z0-9_]*(\\.[a-z][a-z0-9_]*)*$",
        FunctionName::admits,
    ),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))keys/[a-z0-9_-]+/[a-z0-9_-]+$",
        KeyPath::admits,
    ),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))streams/[a-z]+/[a-z0-9_-]+$",
        StreamPath::admits,
    ),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+$",
        ObjectPath::admits,
    ),
    (
        "^(?!streams/feed/)(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))(format|installation|(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+)$",
        BackupPath::admits,
    ),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))(format|installation|(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+)$",
        StoragePath::admits,
    ),
    ("^[A-Za-z0-9_-]{43}$", Bytes::<32>::admits),
    ("^[A-Za-z0-9_-]{86}$", Bytes::<64>::admits),
    ("^[0-9a-f]{2}$", TwoDigits::admits),
    ("^[0-9]{4}(0[1-9]|1[0-2])$", Month::admits),
];

/// What FMT-1.4 asks of some of them besides, said here in another way than in the code: the day exists, and there are no
/// bits left over.
const STRICTER: [(&str, &str); 4] = [
    (
        "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]\\.[0-9]{3}Z$",
        "^(?!.{5}(02-3|0[469]-31|11-31))((?!.{5}02-29)|(?=[0-9]{2}(0[48]|[2468][048]|[13579][26])|([02468][048]|[13579][26])00))[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]\\.[0-9]{3}Z$",
    ),
    (
        "^[A-Za-z0-9_-]+$",
        "^(?!$)([A-Za-z0-9_-]{4})*([A-Za-z0-9_-][AQgw]|[A-Za-z0-9_-]{2}[AEIMQUYcgkosw048])?$",
    ),
    (
        "^[A-Za-z0-9_-]{43}$",
        "^[A-Za-z0-9_-]{42}[AEIMQUYcgkosw048]$",
    ),
    ("^[A-Za-z0-9_-]{86}$", "^[A-Za-z0-9_-]{85}[AQgw]$"),
];

/// The same schema, with those patterns.
fn stricter(mut schema: Value) -> Value {
    for place in places(&schema) {
        let Some(Value::String(text)) = schema.pointer_mut(&place) else {
            continue;
        };
        if let Some((_, other)) = STRICTER.iter().find(|(pattern, _)| pattern == text) {
            *text = (*other).to_owned();
        }
    }
    schema
}

/// Every `pattern` of a schema, at any depth.
fn patterns(schema: &Value) -> Vec<&str> {
    let inner: Vec<&Value> = match schema {
        Value::Object(words) => words.values().collect(),
        Value::Array(items) => items.iter().collect(),
        _ => Vec::new(),
    };
    let own = schema.get("pattern").and_then(Value::as_str);
    own.into_iter()
        .chain(inner.into_iter().flat_map(patterns))
        .collect()
}

#[test]
fn con_1_3_a_form_admits_exactly_what_its_pattern_admits() {
    let sources: Value = serde_json::from_str(SOURCES).unwrap();
    for pattern in patterns(&sources) {
        assert!(
            FORMS.iter().any(|(known, _)| *known == pattern),
            "{pattern}"
        );
    }
    for (pattern, admits) in FORMS {
        // Only those of the contracts that have it: among the texts of all, few would be near.
        let of_pattern = TYPES.iter().map(|(contract, _)| source(contract));
        let of_pattern = of_pattern.filter(|one| patterns(one).contains(&pattern));
        let examples: Vec<Value> = of_pattern.map(|mut one| one["valid"].take()).collect();
        let validator = jsonschema::validator_for(&stricter(json!({"pattern": pattern}))).unwrap();
        let mut alterations = Alterations::of(&examples);
        let mut admitted = 0;
        for _ in 0..TEXTS {
            let text = alterations.near();
            assert_eq!(
                admits(&text),
                validator.is_valid(&json!(text)),
                "{pattern}: {text:?}"
            );
            admitted += usize::from(admits(&text));
        }
        // Both answers are proved.
        let refused = TEXTS - admitted;
        assert!(admitted.min(refused) > 50, "{pattern}: {admitted}");
    }
}

/// Where a name goes in each form of the storage: the contract, the place of its schema that has the form, and texts in
/// which `*` is the name.
const NAMED: [(&str, &str, Admits, &[&str]); 6] = [
    (
        "nucifraga.stream_start-1",
        "/properties/id",
        Identifier::admits,
        &["*"],
    ),
    (
        "nucifraga.stored_event-1",
        "/properties/body/oneOf/0/properties/key",
        KeyPath::admits,
        &["keys/*/a", "keys/a/*"],
    ),
    (
        "nucifraga.backup-1",
        "/properties/left_out/items",
        StreamPath::admits,
        &["streams/audit/*"],
    ),
    (
        "nucifraga.backup-1",
        "/properties/damaged/items",
        ObjectPath::admits,
        &["blobs/*/a/b", "blobs/a/*/b", "blobs/a/b/*"],
    ),
    (
        "nucifraga.audit_record-1",
        "/properties/about/properties/path",
        StoragePath::admits,
        &["blobs/*/a/b", "blobs/a/*/b", "blobs/a/b/*"],
    ),
    (
        "nucifraga.backup-1",
        "/properties/files/items/properties/path",
        BackupPath::admits,
        &["blobs/*/a/b", "blobs/a/*/b", "blobs/a/b/*"],
    ),
];

#[test]
fn fmt_3_1_no_name_of_the_storage_is_one_that_windows_reserves() {
    let numbered = ["com", "lpt"].map(|port| (0..=9).map(move |digit| format!("{port}{digit}")));
    let reserved = ["con", "prn", "aux", "nul"].map(str::to_owned);
    let reserved = reserved.into_iter().chain(numbered.into_iter().flatten());
    let near = ["console", "com10", "com", "nul-1"].map(str::to_owned);
    let names: Vec<(String, bool)> = reserved
        .map(|name| (name, false))
        .chain(near.map(|name| (name, true)))
        .collect();
    for (contract, place, admits, texts) in NAMED {
        let schema = source(contract)["schema"].take();
        let validator = jsonschema::validator_for(schema.pointer(place).unwrap()).unwrap();
        for (name, is_admitted) in &names {
            for text in texts.iter().map(|text| text.replace('*', name)) {
                assert_eq!(
                    validator.is_valid(&json!(text)),
                    *is_admitted,
                    "schema: {text}"
                );
                assert_eq!(admits(&text), *is_admitted, "type: {text}");
            }
        }
    }
}

/// Everything that a schema says is in its type: both accept and refuse the same documents, each one a valid example
/// with one, two or three things changed.
#[test]
fn con_1_3_a_type_admits_exactly_what_its_schema_admits() {
    for (contract, through) in TYPES {
        let validator =
            jsonschema::validator_for(&stricter(source(contract)["schema"].take())).unwrap();
        let valid = examples(contract, "valid");
        let valid: Vec<Value> = valid.into_iter().map(|(_, document)| document).collect();
        let mut alterations = Alterations::of(&valid);
        let mut accepted = 0;
        for _ in 0..ALTERED {
            let document = alterations.next(&valid);
            let is_valid = validator.is_valid(&document);
            let through = through(&bytes(&document));
            assert_eq!(through.is_ok(), is_valid, "{contract}: {document}");
            if let Ok(written) = through {
                accepted += 1;
                assert_eq!(parse(&written), document, "{contract}");
            }
        }
        // Neither all of them nor almost none: both answers are proved.
        let both = ALTERED / 50..ALTERED / 2;
        assert!(both.contains(&accepted), "{contract}: {accepted}");
    }
}

/// What a contract leaves open, because what goes there has a schema of its own.
fn is_open(contract: &str, place: &str) -> bool {
    contract == "nucifraga.outside_seal-1" && place.starts_with("/seal/body")
}

/// The document with one more field in each of its objects, one at a time.
fn with_unknown_fields(contract: &str, document: &Value) -> Vec<Value> {
    let altered = |place: &String| {
        if is_open(contract, place) {
            return None;
        }
        let mut altered = document.clone();
        let object = altered.pointer_mut(place)?.as_object_mut()?;
        object.insert("unknown".to_owned(), Value::Null);
        Some(altered)
    };
    places(document).iter().filter_map(altered).collect()
}

#[test]
fn con_1_1_an_unknown_field_is_refused_in_each_schema() {
    for (contract, through) in TYPES {
        for (name, mut document) in examples(contract, "valid") {
            // The body of an event in clear has its own schema, by its kind.
            if contract.contains("stored_event") && document["body"].get("data").is_none() {
                document["body"] = json!({"key": "keys/_/a", "data": "A".repeat(38)});
            }
            for altered in with_unknown_fields(contract, &document) {
                let refused = matches!(through(&bytes(&altered)), Err(Refusal::OutOfSchema { .. }));
                assert!(refused, "{contract}, {name}: {altered}");
            }
        }
    }
}

/// The body of an event is the only part that the contracts leave open.
#[test]
fn fmt_1_5_what_is_accepted_alone_is_read_again_inside_its_batch() {
    let event = &source("nucifraga.stored_event-1")["valid"]["simplest"];
    let body = |levels: usize| {
        let inner = levels.saturating_sub(1);
        let text = format!("{{\"a\": {}{}}}", "[".repeat(inner), "]".repeat(inner));
        Json::read(text.as_bytes()).unwrap()
    };
    let mut event = StoredEvent::read(&bytes(event)).unwrap();
    let deepest = StoredEventBodyClear::from_json(body(64)).unwrap();
    event.body = StoredEventBody::Clear(deepest);
    let batch = List::<StoredEvent, 1, 500>::new(vec![event]).unwrap();
    let written = batch.to_json().canonical();
    assert_eq!(List::read(&written), Ok(batch));
    assert_eq!(
        StoredEventBodyClear::from_json(body(65)),
        Err(Refusal::NotJson)
    );
}

fn identity<T: Contract>(contract: &str) -> String {
    let example = &source(contract)["valid"]["simplest"];
    let document = T::read(&bytes(example)).unwrap();
    hash(&document).as_str().to_owned()
}

/// The identities were calculated apart, by `digest` of `models/formats_write.py`. Each platform runs this test.
#[test]
fn con_1_2_a_document_has_the_same_identity_on_every_platform() {
    for (identity, expected) in [
        (
            identity::<Backup>("nucifraga.backup-1"),
            "701e0dd78d6ec2987d8f713af44f4bc6450c72b70b1ac2e838bbcb415f759ce3",
        ),
        (
            identity::<Error>("nucifraga.error-1"),
            "4caa5997afa681e70c8064456d83bd29435eee119bfc7398e6e49b74998e84b2",
        ),
        (
            identity::<Report>("nucifraga.report-1"),
            "4f46d3469da4b70b043dd6f9d7d2234a101c45198f872f1fc77b01b670c1972f",
        ),
        (
            identity::<StoredEvent>("nucifraga.stored_event-1"),
            "84e87aaa53681954edef099ee3af4264faf16f83a8030324ddcd22bf901da238",
        ),
        (
            identity::<StreamStart>("nucifraga.stream_start-1"),
            "26271d3f301f741c7b1b56b1f721f3aa06d94ec77b9662b5f4c87c8b85239bc4",
        ),
    ] {
        assert_eq!(identity, expected);
    }
}
