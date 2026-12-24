use std::cell::Cell;

use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};

use super::separate_reader::{self, Tree};
use crate::{Integer, Json, Refusal};

/// How many invented documents are compared.
const DOCUMENTS: u32 = 10_000;

/// The same cases in every run (ENG-1.5).
fn runner(cases: u32) -> TestRunner {
    let config = Config {
        cases,
        failure_persistence: None,
        ..Config::default()
    };
    TestRunner::new_with_rng(config, TestRng::deterministic_rng(RngAlgorithm::ChaCha))
}

/// Characters of every kind: with an escape, control ones, and those whose order in UTF-8 and in UTF-16 is not the same.
fn text() -> impl Strategy<Value = String> {
    let character = prop_oneof![
        prop::char::range('a', 'e'),
        prop::char::range('\0', '\u{ff}'),
        prop::char::range('\u{e000}', '\u{ffff}'),
        prop::char::range('\u{10000}', '\u{1ffff}'),
        any::<char>(),
    ];
    prop::collection::vec(character, 0..6).prop_map(String::from_iter)
}

fn number() -> impl Strategy<Value = i64> {
    let (least, most) = (-9_007_199_254_740_991_i64, 9_007_199_254_740_991_i64);
    prop_oneof![-9..=9_i64, least..=most, Just(least), Just(most)]
}

fn tree() -> impl Strategy<Value = Tree> {
    let leaf = prop_oneof![
        Just(Tree::Null),
        any::<bool>().prop_map(Tree::Truth),
        number().prop_map(Tree::Number),
        text().prop_map(Tree::Text),
    ];
    leaf.prop_recursive(4, 24, 5, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..5).prop_map(Tree::List),
            prop::collection::hash_map(text(), inner, 0..5)
                .prop_map(|members| Tree::Object(members.into_iter().collect())),
        ]
    })
}

/// The same document in another way: with spaces, in the order in which it comes, and with every character that is not a
/// letter by its number, half of them in capitals.
fn written(tree: &Tree, capitals: &Cell<bool>) -> String {
    let quoted = |text: &str| {
        let units = text.encode_utf16().map(|unit| {
            capitals.set(!capitals.get());
            match char::from_u32(u32::from(unit)) {
                Some(letter @ 'a'..='c') => letter.to_string(),
                _ if capitals.get() => format!("\\u{unit:04X}"),
                _ => format!("\\u{unit:04x}"),
            }
        });
        format!("\"{}\"", units.collect::<String>())
    };
    match tree {
        Tree::Null => "null".to_owned(),
        Tree::Truth(truth) => truth.to_string(),
        Tree::Number(number) => number.to_string(),
        Tree::Text(text) => quoted(text),
        Tree::List(items) => {
            let items: Vec<String> = items.iter().map(|item| written(item, capitals)).collect();
            format!("[ {} ]", items.join(" ,\n"))
        }
        Tree::Object(members) => {
            let members: Vec<String> = members
                .iter()
                .map(|(name, value)| format!("{} :\t{}", quoted(name), written(value, capitals)))
                .collect();
            format!("{{ {} }}", members.join(", "))
        }
    }
}

/// Its names in the order of the canonical form.
fn in_order(tree: Tree) -> Tree {
    match tree {
        Tree::List(items) => Tree::List(items.into_iter().map(in_order).collect()),
        Tree::Object(members) => {
            let mut members: Vec<(String, Tree)> = members
                .into_iter()
                .map(|(name, value)| (name, in_order(value)))
                .collect();
            members.sort_by_key(|(name, _)| name.encode_utf16().collect::<Vec<u16>>());
            Tree::Object(members)
        }
        other => other,
    }
}

#[test]
fn fmt_1_1_invented_documents_are_read_the_same_by_the_separate_reader() {
    let compared = Cell::new(0);
    let result = runner(DOCUMENTS).run(&tree(), |tree| {
        let document = written(&tree, &Cell::new(false));
        let canonical = Json::read(document.as_bytes()).unwrap().canonical();
        prop_assert_eq!(separate_reader::read(&canonical), Some(in_order(tree)));
        prop_assert_eq!(Json::read(&canonical).unwrap().canonical(), canonical);
        compared.set(compared.get() + 1);
        Ok(())
    });
    result.unwrap();
    assert_eq!(compared.get(), DOCUMENTS);
}

fn refused(document: &[u8]) -> bool {
    Json::read(document) == Err(Refusal::NotJson)
}

#[test]
fn fmt_1_2_a_number_is_whole_exact_and_written_in_its_only_way() {
    for number in [
        "-0.0",
        "1e3",
        "+1",
        "01",
        "-01",
        "-0",
        "1.0",
        "1E3",
        "0e0",
        "9007199254740992",
        "-9007199254740992",
        "18446744073709551616",
        "99999999999999999999999999",
        "NaN",
        "Infinity",
    ] {
        assert!(refused(number.as_bytes()), "{number}");
        assert!(
            refused(format!("{{\"a\": [{number}]}}").as_bytes()),
            "{number}"
        );
    }
    for number in [0, 1, -1, 9_007_199_254_740_991, -9_007_199_254_740_991] {
        let read = Json::read(number.to_string().as_bytes()).unwrap();
        assert_eq!(read, Json::Number(Integer::new(number).unwrap()));
        assert_eq!(read.canonical(), number.to_string().into_bytes());
    }
}

#[test]
fn fmt_1_5_what_makes_a_document_invalid_is_refused() {
    for document in [
        &br#"{"a": 1, "a": 1}"#[..],
        br#"{"a": 1, "\u0061": 2}"#,
        br#"[{"b": {"a": 1, "c": 2, "a": 3}}]"#,
        b"\"\xff\"",
        b"{\"\xc3\": 1}",
        b"\"\xed\xa0\x80\"",
        br#""\ud800""#,
        br#""\udc00\ud800""#,
        b"\xef\xbb\xbf{}",
        b"9007199254740992",
        b"",
        b"{} {}",
        b"{",
        b"[1,]",
        b"\"\n\"",
        b"{a: 1}",
    ] {
        assert!(refused(document), "{:?}", String::from_utf8_lossy(document));
    }
}

/// A document that only wants to exhaust the reader is refused, and does not stop the program.
#[test]
fn fmt_1_5_a_document_too_deep_is_refused() {
    let nested = |depth: usize| [vec![b'['; depth], vec![b']'; depth]].concat();
    assert!(Json::read(&nested(100)).is_ok());
    assert!(refused(&nested(101)));
    assert!(refused(&nested(128)));
    assert!(refused(&nested(1_000_000)));
}

#[test]
fn eng_1_13_what_a_document_holds_is_not_printed() {
    let document = br#"{"password": ["secret", 42, true, null, {"a": "secret"}]}"#;
    let json = Json::read(document).unwrap();
    let Json::Object(object) = &json else {
        panic!("{json:?}")
    };
    let Some(Json::List(items)) = object.get("password") else {
        panic!("{object:?}")
    };
    assert!(object.get("other").is_none());
    let printed = format!(
        "{json:?} {object:?} {items:?} {:?}",
        Json::List(items.clone())
    );
    for held in ["password", "secret", "42", "true", "\"a\""] {
        assert!(!printed.contains(held), "{printed}");
    }
}
