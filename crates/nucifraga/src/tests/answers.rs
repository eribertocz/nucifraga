use nucifraga_contracts::types::report_1::Report;
use nucifraga_contracts::{Code, Shape, UtcInstant, Word};

use super::catalogs::errors;
use crate::answer::{Answer, Fault, Faults, Note};
use crate::texts::{Catalog, Language, Value};

/// Something for each word between braces of the texts, with the longest that a person can write.
fn values() -> Vec<(&'static str, Value)> {
    let long = || Value::Written("a\u{7}".repeat(500));
    let short = |text: &str| Value::Whole(text.to_owned());
    vec![
        ("key", long()),
        ("other", long()),
        ("path", long()),
        ("inside", long()),
        ("file", long()),
        ("command", long()),
        ("near", short("storage.path")),
        ("commands", short("check, keys change, verify-backup")),
        ("form", short("nucifraga check --config <file> [--json]")),
        ("admitted", Value::Text("admitted.storage.key".to_owned())),
        ("reason", Value::Text("together.http".to_owned())),
        ("version", short("0.1.0")),
        ("later", short("0.11")),
        ("line", short("7")),
        ("count", short("12")),
        ("number", short("812")),
        ("outside", short("815")),
        ("kid", short("UDDReOZl1ipXAfp9wYsm13sDBMK5og--QWdBjzuf6o4")),
        ("address", short("127.0.0.1")),
        ("port", short("47403")),
        ("request", short("d3b07384-d9a0-4c9b-8f3e-2a1b6c5d4e3f")),
        ("undo", long()),
        ("keep", long()),
        ("limit", Value::Size(1 << 20)),
        ("size", Value::Size(1 << 30)),
        (
            "date",
            Value::Date(UtcInstant::ours("2026-12-23T10:00:00.000Z").unwrap()),
        ),
    ]
}

fn fault(code: Code, key: &str) -> Fault {
    let case = key.split_once('.').map_or("", |(_, case)| case);
    Fault::new(code, case, &"a\u{7}".repeat(500), values())
}

fn both() -> [Catalog; 2] {
    [Language::English, Language::Spanish].map(|language| Catalog::of(language).unwrap())
}

#[test]
fn err_1_1_every_code_of_the_product_builds_an_error_with_all_its_parts() {
    for catalog in both() {
        for (code, key) in errors() {
            let answer = Answer::new("check", fault(code, &key).into(), Vec::new());
            let report = Report::read(answer.json(&catalog).unwrap().as_bytes()).unwrap();
            let [finding] = report.findings.items() else {
                panic!("{key}");
            };
            assert_eq!(finding.code.as_str(), code.word());
            assert_eq!(finding.class, code.class());
            assert_eq!(finding.about.as_str().chars().count(), 100);
        }
    }
}

#[test]
fn txt_1_1_each_error_says_its_three_parts_in_their_order() {
    for catalog in both() {
        for (code, key) in errors() {
            let part = |part: &str| catalog.fill(&format!("{key}.{part}"), &values()).unwrap();
            let [happened, not_done, next] = ["happened", "not_done", "next"].map(part);
            let done = Note::new("probe.ok", Vec::new());
            let answer = Answer::new("check", fault(code, &key).into(), vec![done]);
            let end = catalog.text("probe.ok").unwrap();
            assert_eq!(
                answer.sentences(&catalog).unwrap(),
                format!("{} {happened} {not_done} {next}\n{end}\n", code.word())
            );
            let report = Report::read(answer.json(&catalog).unwrap().as_bytes()).unwrap();
            let finding = &report.findings.items()[0];
            assert_eq!(finding.message.as_str(), format!("{happened} {not_done}"));
            assert_eq!(finding.what_to_do.as_str(), next);
            assert_eq!(report.notes.items()[0].as_str(), end);
        }
    }
}

#[test]
fn txt_1_5_an_answer_with_too_much_is_still_a_valid_report() {
    let mut faults = Faults::default();
    (0..1_500).for_each(|_| faults.push(fault(Code::StoDamaged, "nuc_sto_damaged.item")));
    assert_eq!(faults.count(), 1_500);
    let mut notes: Vec<Note> = (0..1_500)
        .map(|_| Note::new("check.note.no-modules", Vec::new()))
        .collect();
    notes.push(Note::new("check.ok", Vec::new()));
    let answer = Answer::new("check", faults, notes);
    let [english, _] = both();
    let report = Report::read(answer.json(&english).unwrap().as_bytes()).unwrap();
    assert_eq!(report.findings.items().len(), 1_000);
    let notes = report.notes.items();
    assert_eq!(notes.len(), 1_000);
    assert_eq!(notes[998].as_str(), "There are 502 more like these.");
    assert_eq!(notes[999].as_str(), english.text("check.ok").unwrap());
    let sentences = answer.sentences(&english).unwrap();
    assert_eq!(sentences.lines().count(), 2_000);
}

#[test]
fn ops_1_1_the_code_of_the_first_error_decides_the_exit() {
    let exit =
        |code| Answer::new("check", Fault::new(code, "", "", Vec::new()).into(), vec![]).exit();
    assert_eq!(
        Answer::new("check", Faults::default(), Vec::new()).exit(),
        0
    );
    assert_eq!(exit(Code::DelCommand), 2);
    assert_eq!(exit(Code::DelCommandLater), 2);
    assert_eq!(exit(Code::DelConfiguration), 3);
    assert_eq!(exit(Code::StoKey), 3);
    assert_eq!(exit(Code::StoLocked), 4);
    assert_eq!(exit(Code::StoUnavailable), 4);
    assert_eq!(exit(Code::DelStateNewer), 4);
    assert_eq!(exit(Code::StoDamaged), 5);
    assert_eq!(exit(Code::StoNotConditional), 3);
    assert_eq!(exit(Code::AudCannotRecord), 4);
    assert_eq!(exit(Code::AudBroken), 5);
    assert_eq!(exit(Code::AudNoOutsideCopy), 6);
    for other in [
        Code::ApiInternal,
        Code::ApiRoute,
        Code::DelListen,
        Code::DelNotAnswering,
        Code::LimTooLarge,
        Code::StoNothingKept,
        Code::StoNotEmpty,
    ] {
        assert_eq!(exit(other), 1, "{other:?}");
    }
}
