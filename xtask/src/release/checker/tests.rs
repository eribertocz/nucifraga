use super::{Signed, findings};
#[cfg(unix)]
use super::{Turn, signer};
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

/// What is said of the signer when the checker gives this code to each signature that it finds: how it ends, and what it
/// writes in the screen.
#[cfg(unix)]
fn with_signer(code: &str, turn: Turn) -> (Result<Vec<String>, String>, String) {
    use crate::tests::invented::Invented;

    let program = format!(
        "#!/bin/sh\ncd \"$2\"\nfor one in *.sigstore.json; do\n  test '{code}' || continue\n  \
         said=\"$said$between{{\\\"code\\\": \\\"{code}\\\", \\\"rule\\\": \\\"DLV-4.3\\\", \\\"file\\\": \\\"$one\\\"}}\"\n  \
         between=,\ndone\nprintf '%s' \"{{\\\"findings\\\": [$said]}}\" > \"$4\"\nexit 1\n"
    );
    let invented = Invented::new(&[
        ("checker", &program),
        ("release/a.zip", "a"),
        ("release/a-release.json", "{}"),
    ]);
    let root = invented.repository.root();
    let checker = root.join("checker");
    crate::process::read(std::process::Command::new("chmod").arg("+x").arg(&checker)).unwrap();
    let mut screen = Vec::new();
    let release = root.join("release");
    let ended = signer(&checker, &release, &root.join("work"), turn, &mut screen);
    // It signs a copy: what is published is not touched.
    assert_eq!(
        crate::release::files::names(&release).unwrap(),
        ["a-release.json", "a.zip"]
    );
    let ended = ended
        .map(|found| told(&found))
        .map_err(|problem| problem.to_string());
    (ended, String::from_utf8(screen).unwrap())
}

#[cfg(unix)]
const MISSING: [&str; 4] = [
    "ORN_DLV_SIGNER_UNEXPECTED",
    ".github/workflows/release.yml",
    "CMP-6",
    "nothing was signed or sent",
];

/// After signing it would be late: a signature stays for ever in a public register.
#[test]
#[cfg(unix)]
fn del_1_1_a_tag_stops_before_signing_if_the_checker_does_not_know_who_signs() {
    let (ended, said) = with_signer("ORN_DLV_SIGNER_UNEXPECTED", Turn::Tag);
    let found = ended.unwrap();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        MISSING.iter().all(|part| found[0].contains(part)),
        "{found:?}"
    );
    assert_eq!(said, "");
}

/// What corrects it is not in this repository, and a change may be merged before.
#[test]
#[cfg(unix)]
fn del_1_1_a_rehearsal_only_warns_that_the_checker_does_not_know_who_signs() {
    let (ended, said) = with_signer("ORN_DLV_SIGNER_UNEXPECTED", Turn::Rehearsal);
    assert_eq!(ended, Ok(Vec::new()));
    assert!(said.starts_with("::warning title="), "{said}");
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(MISSING.iter().all(|part| said.contains(part)), "{said}");
}

#[test]
#[cfg(unix)]
fn del_1_1_an_invented_signature_that_is_only_refused_says_nothing_of_who_signs() {
    for turn in [Turn::Tag, Turn::Rehearsal] {
        let refused = with_signer("ORN_DLV_SIGNATURE_INVALID", turn);
        assert_eq!(refused, (Ok(Vec::new()), String::new()));
        // One that says nothing of an invented signature did not look at it.
        let (ended, _) = with_signer("", turn);
        assert!(ended.unwrap_err().contains("did not look"));
    }
}
