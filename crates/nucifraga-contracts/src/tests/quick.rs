//! What is gone through quickly admits, gives and writes exactly what the slow and plain way of before did.

use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestRng, TestRunner};

use crate::form::{Base64url, Form};
use crate::{Json, Text};

type Binary = Text<Base64url, 0, 5000>;

const DIGITS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The bytes of a text as they were read before: each digit is looked for in the list. Nothing, if it has not the form.
fn slowly(text: &str) -> Option<Vec<u8>> {
    let values: Option<Vec<usize>> = text.chars().map(|one| DIGITS.find(one)).collect();
    let bits: String = values?.iter().map(|one| format!("{one:06b}")).collect();
    let (whole, left_over) = bits.split_at(bits.len().saturating_sub(bits.len() % 8));
    let is_exact = !text.is_empty() && left_over.len() < 6 && !left_over.contains('1');
    let bytes = whole.as_bytes().chunks(8);
    let byte = |bits| u8::from_str_radix(std::str::from_utf8(bits).unwrap(), 2).unwrap();
    is_exact.then(|| bytes.map(byte).collect())
}

fn assert_same(text: &str) {
    let read = Binary::as_it_came(text.to_owned()).ok();
    assert_eq!(Base64url::admits(text), read.is_some(), "{text:?}");
    assert_eq!(read.map(|read| read.bytes()), slowly(text), "{text:?}");
}

/// A canonical text as it was written before: character by character.
fn written_slowly(text: &str) -> String {
    let characters = text.chars().map(|one| match one {
        '"' => "\\\"".to_owned(),
        '\\' => "\\\\".to_owned(),
        '\u{8}' => "\\b".to_owned(),
        '\t' => "\\t".to_owned(),
        '\n' => "\\n".to_owned(),
        '\u{c}' => "\\f".to_owned(),
        '\r' => "\\r".to_owned(),
        '\0'..='\u{1f}' => format!("\\u{:04x}", u32::from(one)),
        _ => one.to_string(),
    });
    format!("\"{}\"", characters.collect::<String>())
}

/// The same cases in every run (ENG-1.5).
fn runner() -> TestRunner {
    let config = Config {
        cases: 2000,
        failure_persistence: None,
        ..Config::default()
    };
    TestRunner::new_with_rng(config, TestRng::deterministic_rng(RngAlgorithm::ChaCha))
}

/// With every sign of one byte in each place, and some of more bytes.
#[test]
fn fmt_1_4_every_short_text_is_admitted_and_read_as_before() {
    let signs: Vec<String> = (0..=0x7f_u8)
        .map(char::from)
        .chain(['\u{80}', '\u{c1}', '\u{141}', '\u{2d2d}', '\u{1f600}'])
        .map(String::from)
        .collect();
    assert_same("");
    for first in &signs {
        assert_same(first);
        for second in &signs {
            assert_same(&format!("{first}{second}"));
        }
    }
    for first in DIGITS.chars() {
        for second in DIGITS.chars() {
            for third in DIGITS.chars().chain(['=', '+', '/', ' ', '\n', '\u{e9}']) {
                assert_same(&format!("{first}{second}{third}"));
            }
        }
    }
}

#[test]
fn fmt_1_4_a_long_text_is_admitted_and_read_as_before() {
    let text = proptest::string::string_regex("[A-Za-z0-9_-]{0,300}").unwrap();
    let wrong = (any::<prop::sample::Index>(), any::<char>());
    let result = runner().run(&(text, wrong), |(text, (at, wrong))| {
        assert_same(&text);
        let mut altered: Vec<char> = text.chars().chain(['A']).collect();
        let at = at.index(altered.len());
        altered[at] = wrong;
        assert_same(&String::from_iter(altered));
        Ok(())
    });
    result.unwrap();
}

#[test]
fn fmt_1_4_bytes_are_written_and_read_again_the_same() {
    let bytes = prop::collection::vec(any::<u8>(), 1..3000);
    let result = runner().run(&bytes, |bytes| {
        let text = Binary::of_bytes(&bytes).unwrap();
        prop_assert_eq!(slowly(text.as_str()), Some(bytes.clone()));
        prop_assert_eq!(text.bytes(), bytes);
        Ok(())
    });
    result.unwrap();
}

/// Each character of one byte, and some of more, at each place of a text around the length of a machine word.
#[test]
fn fmt_1_1_a_text_is_written_as_before() {
    let written = |text: &str| {
        let canonical = Json::Text(text.to_owned()).canonical();
        assert_eq!(canonical, written_slowly(text).into_bytes(), "{text:?}");
    };
    let characters = (0..=0xff_u8).map(char::from);
    for one in characters.chain(['\u{122}', '\u{25c}', '\u{2028}', '\u{1f600}']) {
        for before in 0..34 {
            written(&format!("{}{one}", "a".repeat(before)));
            written(&format!("{}{one}\u{e9}b", "a".repeat(before)));
        }
    }
    let result = runner().run(&any::<String>(), |text| {
        written(&text);
        Ok(())
    });
    result.unwrap();
}
