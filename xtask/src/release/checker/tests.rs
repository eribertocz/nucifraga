use super::{Signed, findings};
use crate::tests::invented::{assert_one, told};

/// A report of the checker with these findings.
fn report(findings: &str) -> Vec<u8> {
    format!("{{\"module\": \"nucifraga\", \"findings\": [{findings}]}}").into_bytes()
}

const UNSIGNED: &str =
    r#"{"code": "ORN_DLV_SIGNATURE_MISSING", "rule": "DLV-4.2", "file": "a.zip"}"#;
const LAYOUT: &str = r#"{"code": "ORN_DLV_SHEET_INVALID", "rule": "DLV-5.2", "file": "a.json", "location": "/homepage"}"#;

#[test]
fn del_1_1_any_finding_of_the_checker_stops_the_version() {
    assert_eq!(told(&findings(&report(""), Signed::Yes).unwrap()), [""; 0]);
    for signed in [Signed::Yes, Signed::NotYet] {
        let found = findings(&report(LAYOUT), signed).unwrap();
        assert_one(
            &found,
            &["a.json/homepage", "ORN_DLV_SHEET_INVALID", "DLV-5.2"],
        );
    }
}

#[test]
fn del_1_1_only_a_rehearsal_goes_without_signatures() {
    let both = report(&format!("{UNSIGNED}, {LAYOUT}"));
    assert_eq!(findings(&both, Signed::Yes).unwrap().len(), 2);
    assert_one(
        &findings(&both, Signed::NotYet).unwrap(),
        &["ORN_DLV_SHEET_INVALID"],
    );
}

#[test]
fn del_1_1_a_report_that_cannot_be_read_is_not_taken_as_good() {
    for text in ["", "{}", "[]", "{\"findings\": null}"] {
        assert!(findings(text.as_bytes(), Signed::Yes).is_err(), "{text}");
    }
}

/// A checker that writes this report and ends with this code.
#[cfg(unix)]
fn with_checker(report: &[u8], code: u8, signed: Signed) -> Result<usize, String> {
    use crate::tests::invented::Invented;

    let report = String::from_utf8(report.to_vec()).unwrap();
    let program = format!("#!/bin/sh\nprintf '%s' '{report}' > \"$4\"\nexit {code}\n");
    let invented = Invented::new(&[("checker", &program)]);
    let root = invented.repository.root();
    let checker = root.join("checker");
    crate::process::read(std::process::Command::new("chmod").arg("+x").arg(&checker)).unwrap();
    super::check(&checker, root, &root.join("report"), signed)
        .map(|found| found.len())
        .map_err(|problem| problem.to_string())
}

#[test]
#[cfg(unix)]
fn del_1_1_the_answer_of_the_checker_and_its_report_say_the_same() {
    assert_eq!(with_checker(&report(""), 0, Signed::Yes), Ok(0));
    assert_eq!(with_checker(&report(UNSIGNED), 1, Signed::NotYet), Ok(0));
    assert_eq!(with_checker(&report(LAYOUT), 1, Signed::Yes), Ok(1));
    for (report, code, signed) in [
        // It could not look at everything, and says so only with its code.
        (report(""), 2, Signed::Yes),
        // Nothing lacks a signature where nothing was signed: it did not look.
        (report(""), 0, Signed::NotYet),
    ] {
        let refused = with_checker(&report, code, signed).unwrap_err();
        assert!(refused.contains("not that of its report"), "{refused}");
    }
}
