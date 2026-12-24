//! What the compiler and clippy refuse with the lints of `Cargo.toml`, in an invented crate.

use serde_json::Value;

use crate::process;
use crate::tests::invented::{Invented, this_repository};

/// The names of the lints that a crate with this code breaks.
fn broken(code: &str) -> Vec<String> {
    let this = this_repository();
    let manifest: toml::Table = this.read("Cargo.toml").unwrap().parse().unwrap();
    let mut invented = toml::Table::new();
    invented.insert(
        "package".to_owned(),
        toml::toml! { name = "invented" edition = "2024" }.into(),
    );
    invented.insert("lints".to_owned(), manifest["workspace"]["lints"].clone());
    let invented = Invented::new(&[
        ("Cargo.toml", &invented.to_string()),
        ("clippy.toml", &this.read("clippy.toml").unwrap()),
        ("src/lib.rs", &format!("//! Invented.\n{code}")),
    ]);
    let mut clippy = process::cargo(invented.repository.root());
    let ended = process::run(clippy.args([
        "clippy",
        "--quiet",
        "--all-targets",
        "--message-format=json",
    ]))
    .unwrap();
    let lines = ended
        .output
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    let mut names: Vec<String> = lines
        .filter(|line| line["message"]["level"] == "error")
        .filter_map(|line| line["message"]["code"]["code"].as_str().map(str::to_owned))
        .collect();
    names.sort();
    names.dedup();
    assert_eq!(names.is_empty(), ended.success, "{}", ended.everything());
    names
}

fn function(body: &str) -> String {
    format!(
        "/// Does it.\npub fn invented(list: &[u8], one: Option<u8>, two: usize) -> usize {{\n{body}\ntwo\n}}\n"
    )
}

#[test]
fn tec_1_3_what_may_stop_the_program_is_refused() {
    for (body, lint) in [
        ("one.unwrap();", "clippy::unwrap_used"),
        ("one.expect(\"a\");", "clippy::expect_used"),
        ("if two == 1 { panic!(\"a\"); }", "clippy::panic"),
        ("if two == 1 { todo!(); }", "clippy::todo"),
        ("if two == 1 { unreachable!(); }", "clippy::unreachable"),
        ("let _a = list[two];", "clippy::indexing_slicing"),
        ("let two = two + 1;", "clippy::arithmetic_side_effects"),
        (
            "unsafe { std::hint::unreachable_unchecked() };",
            "unsafe_code",
        ),
    ] {
        assert!(broken(&function(body)).contains(&lint.to_owned()), "{body}");
    }
    let test = "#[cfg(test)]\nmod tests {\n    #[test]\n    fn one() {\n        assert_eq!([Some(1)][0].unwrap(), 1);\n    }\n}\n";
    assert_eq!(broken(test), [""; 0]);
}

#[test]
fn eng_1_4_a_discarded_result_is_refused() {
    for (body, lint) in [
        ("std::fs::remove_file(\"a\");", "unused_must_use"),
        (
            "let _ = std::fs::remove_file(\"a\");",
            "clippy::let_underscore_must_use",
        ),
        (
            "std::fs::remove_file(\"a\").ok();",
            "clippy::unused_result_ok",
        ),
    ] {
        assert!(
            broken(&function(body)).contains(&lint.to_owned()),
            "{body}: {:?}",
            broken(&function(body))
        );
    }
}

#[test]
fn eng_1_7_what_is_public_says_what_it_promises_and_when_it_fails() {
    assert_eq!(broken("pub fn one() {}"), ["missing_docs"]);
    assert_eq!(
        broken("/// One.\npub struct One {\n    pub two: u8,\n}"),
        ["missing_docs"]
    );
    let fails = "/// One.\npub fn one() -> Result<(), String> {\n    Err(String::new())\n}\n";
    assert_eq!(broken(fails), ["clippy::missing_errors_doc"]);
}

#[test]
fn eng_1_8_code_without_use_is_refused() {
    assert_eq!(broken("fn one() {}"), ["dead_code"]);
    assert_eq!(broken("use std::fmt;"), ["unused_imports"]);
    assert_eq!(
        broken("mod one {\n    /// Two.\n    pub fn two() {}\n}"),
        ["dead_code", "unreachable_pub"]
    );
}
