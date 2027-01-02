//! How the program is asked and how it answers, in both languages.

use std::ffi::OsString;
use std::path::Path;

use serde_json::Value;

use super::shared::{Cases, Folder, Report};
use crate::program::{Answer, answer};
use crate::schema::admits;

const KID: &str = "UDDReOZl1ipXAfp9wYsm13sDBMK5og--QWdBjzuf6o4";

fn asked(arguments: &[&str], system: Option<&str>) -> Answer {
    let arguments: Vec<OsString> = arguments.iter().map(Into::into).collect();
    answer(&arguments, system).unwrap()
}

fn path(folder: &Folder) -> &str {
    folder.path.to_str().unwrap()
}

#[test]
fn ops_1_1_what_is_written_wrongly_is_2_and_says_how_it_is_written() {
    let folder = Folder::new();
    let folder = path(&folder);
    let form = "NUC_DEL_COMMAND The command nucifraga-verify is not written that way. Nothing was done. \
        Write it like this: nucifraga-verify --key <kid> [--storage <folder>] [--outside <folder>] [--language <es|en>] [--json].";
    for wrong in [
        &["verify"][..],
        &["--storage", folder],
        &["--key", KID, "--storage"],
        &["--key", KID, "--storage", "--outside"],
        &["--key", "--storage", folder],
        &["--key", KID, "--storage", folder, "--storage", folder],
        &["--key", KID, "--storage", folder, "--language", "fr"],
        &["--key", KID, "--storage", folder, "--json=1", "a"],
    ] {
        let answer = asked(wrong, None);
        assert_eq!((answer.exit, answer.text.as_str()), (2, form), "{wrong:?}");
    }
}

#[test]
fn ops_1_1_without_any_folder_it_says_which_ones_it_needs() {
    for wrong in [&[][..], &["--key", KID], &["--language", "en"]] {
        let answer = asked(wrong, Some("C"));
        assert_eq!(answer.exit, 2);
        let begins = "NUC_DEL_COMMAND This command needs one folder at least to look at. Nothing was checked. Give --storage";
        assert!(answer.text.starts_with(begins), "{}", answer.text);
    }
}

#[test]
fn ops_1_1_a_key_or_a_folder_that_is_not_one_says_what_it_should_be() {
    let folder = Folder::new();
    folder.write("file", b"");
    let missing = folder.path.join("none").to_str().unwrap().to_owned();
    let file = folder.path.join("file").to_str().unwrap().to_owned();
    let storage = path(&folder);
    for (wrong, value, admitted) in [
        (
            ["--key", KID, "--storage", &missing],
            missing.as_str(),
            "The folder of the data, or of a backup",
        ),
        (
            ["--key", KID, "--outside", &file],
            file.as_str(),
            "The folder of the outside copy",
        ),
        (
            ["--key", "abc", "--storage", storage],
            "abc",
            "The number of a key, of 43 characters",
        ),
        (["--key", "--", "--storage", storage], "", ""),
    ] {
        let mut wrong = wrong.to_vec();
        wrong.push("--json");
        let answer = asked(&wrong, None);
        let report = Report::of(&answer);
        assert_eq!(answer.exit, 2);
        let what = report.0["findings"][0]["what_to_do"].as_str().unwrap();
        assert!(what.contains(admitted), "{what}");
        assert_eq!(report.findings()[0].1, value);
    }
}

#[test]
fn aud_2_5_a_kid_that_begins_with_two_hyphens_is_a_kid() {
    let kid = KID.replacen("UD", "--", 1);
    let case = Cases::named("only the storage");
    let answer = asked(&["--key", &kid, "--storage", path(&case.storage.1)], None);
    assert_eq!(answer.exit, 5);
}

/// The published schema of the answer, read from its file.
fn schema() -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let schema = root.join("contracts/schemas/nucifraga.report-1.schema.json");
    serde_json::from_slice(&std::fs::read(schema).unwrap()).unwrap()
}

#[test]
fn ops_1_3_every_answer_with_json_is_a_report_in_both_languages() {
    let schema = schema();
    for case in Cases::read().all() {
        for language in ["en", "es"] {
            let mut arguments = case.arguments();
            arguments.extend(["--json", "--language", language].map(OsString::from));
            let report = Report::of(&answer(&arguments, None).unwrap());
            assert!(admits(&schema, &report.0), "{}: {:#}", case.name, report.0);
            assert_eq!(report.0["command"], "nucifraga-verify");
        }
    }
    for wrong in [
        &["--json"][..],
        &["--json", "a"],
        &["--json", "--key", "ñ", "--storage", "."],
    ] {
        let report = Report::of(&asked(wrong, None));
        assert!(admits(&schema, &report.0), "{:#}", report.0);
        assert_eq!(report.0["findings"][0]["class"], "invalid");
    }
}

#[test]
fn ops_1_3_without_json_it_says_the_same_in_sentences() {
    let case = Cases::named("a record altered");
    let arguments = case.arguments();
    let answer = answer(&arguments, None).unwrap();
    let lines: Vec<&str> = answer.text.lines().collect();
    let report = case.report();
    let (code, _, message) = &report.findings()[0];
    assert!(lines[0].starts_with(&format!("{code} {message} Keep the data")));
    assert_eq!(lines[1..], report.notes());
    assert_eq!(answer.exit, 5);
}

#[test]
fn del_2_3_the_language_is_the_one_asked_for_or_that_of_the_system() {
    let spanish = "Esta orden necesita";
    let says = |arguments: &[&str], system| asked(arguments, system).text.contains(spanish);
    for system in ["es_VE.UTF-8", "es", "es.UTF-8", "ES_es"] {
        assert!(says(&[], Some(system)), "{system}");
        assert!(!says(&["--language", "en"], Some(system)));
    }
    for system in [None, Some("C"), Some("est_EE"), Some("en_US.UTF-8")] {
        assert!(!says(&[], system));
        assert!(says(&["--language", "es"], system));
    }
}

#[test]
fn fmt_4_11_what_is_no_fault_is_told_in_the_order_of_the_texts() {
    let notes = |name: &str| Cases::named(name).report().notes();
    assert_eq!(
        notes("history"),
        [
            "The record is whole and unaltered, from 2027-01-01 00:01 UTC to 2027-01-01 00:18 UTC: 9 records, 5 seals."
        ]
    );
    for (name, wanted) in [
        (
            "only the storage",
            &["The outside copy was not looked at"][..],
        ),
        (
            "only what is outside",
            &["Only the outside copy was looked at"],
        ),
        (
            "key changed, signed by both",
            &[
                "In seal 6, of 2027-01-01 00:22 UTC, the key changed to aVBtapLd11SUVKIMGJfPzOEDuN0sXcmzJQNVT-_sKEU, signed by both.",
            ],
        ),
        (
            "the same, accepting both",
            &["and the old one did not sign it."],
        ),
        (
            "restored",
            &["a backup was restored. The outside copy had up to seal 7."],
        ),
        (
            "its beginning expired",
            &["The record begins on 2027-01-01 00:"],
        ),
        (
            "the place was given later",
            &["The outside copy begins with seal 2, of "],
        ),
        (
            "the place was away for more than 90 days",
            &["Seals outside whose list is not there, because the place was away too long: 1."],
        ),
        (
            "the same, without looking outside",
            &[
                "The outside copy was not looked at",
                "Records too new to have a seal yet: 2.",
            ],
        ),
        (
            "the place answered: joined",
            &[
                "and it is not known what there was outside.",
                "In seal 8, of ",
            ],
        ),
        (
            "restored with the place silent",
            &[
                "and it is not known what there was outside.",
                "The outside copy does not have the last seal yet: it has up to seal 7.",
                "The next seal joins them: 2.",
            ],
        ),
    ] {
        let notes = notes(name);
        assert!(
            notes[0].starts_with("The record is whole"),
            "{name}: {notes:#?}"
        );
        assert_eq!(notes.len(), wanted.len() + 1, "{name}: {notes:#?}");
        for (note, wanted) in notes[1..].iter().zip(wanted) {
            assert!(note.contains(wanted), "{name}: {note}");
        }
    }
}

#[test]
fn fmt_4_11_where_there_is_no_record_it_says_so_and_it_is_no_fault() {
    let case = Cases::named("history");
    for stream in ["streams", "blobs"] {
        std::fs::remove_dir_all(case.storage.1.path.join(stream)).unwrap();
    }
    let empty = Folder::new();
    let answer = asked(
        &[
            "--key",
            KID,
            "--storage",
            path(&case.storage.1),
            "--outside",
            path(&empty),
        ],
        None,
    );
    assert_eq!(
        (answer.exit, answer.text.as_str()),
        (0, "There is no record here yet.")
    );
    let answer = asked(&["--key", KID, "--outside", path(&empty)], Some("es"));
    assert!(
        answer
            .text
            .starts_with("Aquí todavía no hay registro.\nSolo se miró")
    );
}

#[test]
fn fmt_4_11_records_without_any_seal_are_told_and_nothing_says_that_they_are_whole() {
    let case = Cases::named("only the storage");
    std::fs::remove_dir_all(case.storage.1.path.join("streams/seals")).unwrap();
    let report = case.report();
    assert_eq!(report.exit(), 0);
    let notes = report.notes();
    assert!(notes.len() == 2 && notes[0].starts_with("The outside copy was not looked at"));
    assert_eq!(notes[1], "Records too new to have a seal yet: 9.");
}

/// A place that answered and was empty: the last seal of a storage whose backup was restored there.
#[test]
fn fmt_4_8_a_restore_says_what_there_was_outside_if_it_is_known() {
    use crate::verification::restore_of;
    let schemas = crate::schema::Schemas::read().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let example = root.join("contracts/examples/nucifraga.seal-1/valid/restored.json");
    let example: Value = serde_json::from_slice(&std::fs::read(example).unwrap()).unwrap();
    for (place, wanted) in [
        ("read", "audit.restored"),
        ("some", "audit.restored-unknown"),
        ("silent", "audit.restored-unknown"),
        ("none", "audit.restored-unknown"),
    ] {
        let mut document = example.clone();
        document["restore"]["outside"] = Value::Null;
        document["restore"]["place"] = place.into();
        let seal = crate::record::Seal::read(&document, &schemas).unwrap();
        let note = restore_of(&seal).unwrap();
        assert_eq!(note.said.key(), wanted, "{place}");
        let outside = note.values.iter().find(|(name, _)| *name == "outside");
        assert_eq!(
            outside.is_some_and(|(_, number)| number == "0"),
            place == "read"
        );
    }
}

#[test]
fn fmt_4_5_an_outside_place_that_was_emptied_has_no_seal_yet() {
    let case = Cases::named("only the storage");
    let empty = Folder::new();
    let answer = asked(
        &[
            "--key",
            KID,
            "--storage",
            path(&case.storage.1),
            "--outside",
            path(&empty),
        ],
        None,
    );
    assert!(
        answer.exit == 0 && answer.text.ends_with("it has up to seal 0."),
        "{}",
        answer.text
    );
}

#[test]
fn txt_1_1_a_report_has_the_first_1000_findings_and_counts_them_all() {
    let case = Cases::named("only the storage");
    for number in 0..1001 {
        let chain = format!("streams/audit/x{number}/000000000001");
        case.storage.1.write(&chain, b"nothing");
    }
    let report = case.report();
    assert!(admits(&schema(), &report.0));
    assert_eq!(report.findings().len(), 1000);
    assert_eq!(report.notes()[0], "Alterations or gaps found: 1001.");
}
