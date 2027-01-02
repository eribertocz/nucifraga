//! Canonical form, hashes, signatures, schemas and texts.

use std::path::Path;

use serde_json::{Value, json};

use crate::fault::Said;
use crate::hash::{Hash, kid};
use crate::schema::{Schemas, admits};
use crate::words::{Language, Words, given};
use crate::{base64url, canonical};

#[test]
fn fmt_1_1_a_document_is_read_only_in_its_canonical_form() {
    let good = "{\"\":null,\"a\":[1,-2,true,false],\"b\":\"\\\"\\\\\\b\\t\\n\\f\\r\\u0001\u{7f}ñ\",\"😀\":{},\"\u{fb01}\":0}";
    let read = canonical::read(good.as_bytes()).unwrap();
    assert_eq!(canonical::write(&read), good.as_bytes());
    for wrong in [
        "{\"b\":1,\"a\":1}",
        "{\"a\":1,\"a\":1}",
        "{\"a\":1, \"b\":1}",
        "{\"\u{fb01}\":0,\"😀\":{}}",
        "\"\\u00f1\"",
        "\"\\/\"",
        "-0",
        "1.0",
        "1e3",
        "9007199254740992",
        "-9007199254740992",
        "18446744073709551615",
        "1 ",
        "\u{feff}1",
        "",
    ] {
        assert!(canonical::read(wrong.as_bytes()).is_none(), "{wrong}");
    }
    assert!(canonical::read(b"\"\xff\"").is_none());
    assert!(canonical::read(b"9007199254740991").is_some());
}

#[test]
fn fmt_1_5_a_document_has_100_levels_at_most() {
    let nested = |levels: usize| "[".repeat(levels) + &"]".repeat(levels);
    assert!(canonical::read(nested(100).as_bytes()).is_some());
    assert!(canonical::read(nested(101).as_bytes()).is_none());
    let objects = "{\"a\":".repeat(101) + "1" + &"}".repeat(101);
    assert!(canonical::read(objects.as_bytes()).is_none());
}

#[test]
fn fmt_1_4_a_binary_value_has_one_way_to_be_written() {
    for bytes in [&b""[..], b"a", b"ab", b"abc", &[0xfb, 0xff, 0xfe]] {
        assert_eq!(base64url::read(&base64url::write(bytes)).unwrap(), bytes);
    }
    assert_eq!(base64url::write(&[0xfb, 0xff]), "-_8");
    for wrong in ["-_9", "-_8=", "+/8", "a", "aaaaa"] {
        assert!(base64url::read(wrong).is_none(), "{wrong}");
    }
}

/// The vectors of RFC 8032 (7.1, test 1) and of RFC 8037 (A.3).
#[test]
fn fmt_2_2_the_kid_of_a_key_is_its_thumbprint() {
    let key = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";
    assert_eq!(kid(key), "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k");
}

#[test]
fn fmt_2_1_the_hash_has_the_name_and_the_version_and_not_the_signatures() {
    let document = json!({"contract": "a", "contract_version": "1.2.3", "signatures": [1]});
    let bytes = b"a\x001\x00{\"contract\":\"a\",\"contract_version\":\"1.2.3\"}";
    assert_eq!(Hash::of_document(&document), Some(Hash::of_bytes(bytes)));
    assert_eq!(Hash::of_document(&json!({"contract": "a"})), None);
    let digits = Hash::of_bytes(b"").to_string();
    assert!(digits.starts_with("e3b0c44298fc1c14") && digits.len() == 64);
    assert_eq!(Hash::of_digits(&digits), Some(Hash::of_bytes(b"")));
    for wrong in [
        digits.trim_start_matches('e'),
        &digits.to_uppercase(),
        &format!("{digits}0"),
    ] {
        assert_eq!(Hash::of_digits(wrong), None);
    }
}

/// The published examples of each contract that the record has.
#[test]
fn fmt_3_3_each_schema_admits_its_good_examples_and_none_of_the_others() {
    let schemas = Schemas::read().unwrap();
    for (name, schema) in [
        ("stored_event", &schemas.stored_event),
        ("seal", &schemas.seal),
        ("audit_start", &schemas.audit_start),
        ("audit_record", &schemas.audit_record),
        ("heads", &schemas.heads),
        ("heads_index", &schemas.heads_index),
        ("outside_seal", &schemas.outside_seal),
    ] {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let folder = root.join(format!("contracts/examples/nucifraga.{name}-1"));
        for (kind, good) in [("valid", true), ("invalid", false)] {
            let mut seen = 0;
            for example in std::fs::read_dir(folder.join(kind)).unwrap() {
                let path = example.unwrap().path();
                if path.to_str().unwrap().ends_with(".expected.json") {
                    continue;
                }
                let example: Value =
                    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
                assert_eq!(admits(schema, &example), good, "{}", path.display());
                seen += 1;
            }
            assert!(seen > 0, "{name}, {kind}");
        }
    }
}

/// One that is not known would refuse every good document, and nobody would know why.
#[test]
fn fmt_3_3_every_word_and_every_pattern_of_the_schemas_is_known() {
    let fits = |pattern: &str, good: &str, wrong: &[&str]| {
        let schema = json!({ "pattern": pattern });
        assert!(admits(&schema, &json!(good)), "{good}");
        for wrong in wrong {
            assert!(!admits(&schema, &json!(wrong)), "{wrong}");
        }
    };
    let schemas = Schemas::read().unwrap();
    let pattern = |schema: &Value, path: &str| {
        let found = schema.pointer(path).unwrap();
        found["pattern"].as_str().unwrap().to_owned()
    };
    let event = |name: &str| pattern(&schemas.stored_event, &format!("/properties/{name}"));
    fits(
        &event("at"),
        "2028-02-29T23:59:59.999Z",
        &[
            "2027-02-29T00:00:00.000Z",
            "2100-02-29T00:00:00.000Z",
            "2027-04-31T00:00:00.000Z",
            "2027-13-01T00:00:00.000Z",
            "2027-01-00T00:00:00.000Z",
            "2027-01-01T24:00:00.000Z",
            "2027-01-01T00:60:00.000Z",
            "2027-01-01T00:00:60.000Z",
            "2027-01-01T00:00:00Z",
        ],
    );
    fits(
        &event("replica"),
        "a_b-9",
        &["", "con", "lpt1", "A", "a/b", &"a".repeat(65)],
    );
    fits(
        &event("contract_version"),
        "1.10.0",
        &["2.0.0", "1.01.0", "1.0", "1.0.0.0", "1..0"],
    );
    fits(
        &event("previous"),
        &"0a".repeat(32),
        &["", "0a", &"0A".repeat(32)],
    );
    let of_key = pattern(
        &schemas.stored_event,
        "/properties/body/oneOf/0/properties/key",
    );
    fits(
        &of_key,
        "keys/_/company-1",
        &["keys/a", "keys/a/b/c", "blobs/a/b", "keys/con/b"],
    );
    let data = pattern(
        &schemas.stored_event,
        "/properties/body/oneOf/0/properties/data",
    );
    fits(&data, "aZ9_-", &["", "a=", "a b"]);
    let about = |name: &str| {
        let path = format!("/properties/about/properties/{name}");
        pattern(&schemas.audit_record, &path)
    };
    fits(
        &about("path"),
        "streams/audit/r1/000000000001",
        &[
            "streams/audit",
            "format/a",
            "other/a/b",
            "streams/aux/a",
            "a",
        ],
    );
    fits(&about("path"), "installation", &[]);
    fits(&about("version"), "0.2.0", &["0.2", "v0.2.0"]);
    fits(
        &about("key"),
        "UDDReOZl1ipXAfp9wYsm13sDBMK5og--QWdBjzuf6o4",
        &["UDDReOZl1ipXAfp9wYsm13sDBMK5og--QWdBjzuf6o5", "a"],
    );
    let code = pattern(&schemas.audit_record, "/properties/code/oneOf/1");
    fits(
        &code,
        "NUC_AUD_NO_OUTSIDE_COPY2",
        &["NUC_AUD", "NUC__A", "AUD_A_B", "NUC_A_", "NUC_a_B", "NUC"],
    );
    let month = pattern(&schemas.seal, "/properties/removals/items/properties/month");
    fits(&month, "202712", &["202713", "202700", "20271", "2027-1"]);
    assert!(!admits(&json!({"pattern": "^a$"}), &json!("a")));
    assert!(!admits(&json!({"unevaluatedItems": false}), &json!([])));
}

#[test]
fn txt_1_4_each_text_that_it_says_is_in_both_languages() {
    let errors = [
        "nuc_aud_broken.altered",
        "nuc_aud_broken.missing",
        "nuc_aud_broken.cut",
        "nuc_aud_broken.key",
        "nuc_del_command.form",
        "nuc_del_command.folders",
        "nuc_del_command.file",
        "nuc_del_state_newer",
        "nuc_sto_damaged.item",
        "nuc_sto_damaged.of-another-installation",
        "nuc_sto_unavailable.verifying",
    ];
    let parts = ["happened", "not_done", "next"];
    let errors = errors
        .iter()
        .flat_map(|error| parts.map(|part| format!("{error}.{part}")));
    let said = [
        Said::Ok,
        Said::Failed,
        Said::None,
        Said::StorageOnly,
        Said::OutsideOnly,
        Said::Unsealed,
        Said::KeyChanged,
        Said::KeyReplaced,
        Said::KeyUnknown,
        Said::Restored,
        Said::RestoredUnknown,
        Said::Joined,
        Said::Expired,
        Said::OutsideBegins,
        Said::OutsideBehind,
        Said::NotJoined,
        Said::NoList,
    ];
    let notes = said.iter().map(|said| said.key().to_owned());
    let others = [
        "argument.kid",
        "argument.storage-folder",
        "argument.outside-folder",
        "notes.more",
    ];
    let keys: Vec<String> = errors
        .chain(notes)
        .chain(others.map(str::to_owned))
        .collect();
    for language in [Language::English, Language::Spanish] {
        let words = Words::read(language).unwrap();
        for key in &keys {
            assert_ne!(words.say(key, &[]), *key);
        }
        assert_eq!(words.count(), keys.len(), "one that nobody says");
    }
}

#[test]
fn txt_1_5_what_was_written_is_short_and_everything_in_it_is_seen() {
    let long = format!("/{}/{}", "a".repeat(80), "b".repeat(80));
    let cut = given(long.as_ref());
    assert!(cut.chars().count() == 100 && cut.contains('…') && cut.ends_with(&"b".repeat(39)));
    assert_eq!(
        given("/a\u{1b}\u{a0} /\u{200b}b c".as_ref()),
        "/aU+001BU+00A0U+0020/U+200Bb c"
    );
}

#[cfg(unix)]
#[test]
fn txt_1_5_a_byte_that_is_not_text_is_written_as_its_number() {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::OsStr::from_bytes(b"a\xff\xc3b");
    assert_eq!(given(name), "a%FF%C3b");
}
