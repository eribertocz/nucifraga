use super::{check_conditions, notes, supported};
use crate::checks::tests::context;
use crate::checks::{Context, Place};
use crate::problem::Problem;
use crate::process::Ended;
use crate::release::Release;
use crate::repository::Repository;
use crate::tests::invented::{Invented, assert_one, told};
use crate::tests::whole::{ENGLISH, SPANISH, TEXTS};

const MANIFEST: &str = "[workspace.package]\nversion = \"0.1.0\"\nrepository = \"https://github.com/invented/invented\"\n";
const CHANGES: &str =
    "# Changes\n\n## Unreleased\n\n## 0.1.0\n\nIt starts.\n\n## 0.0.9\n\nOther.\n";
const SECURITY: &str = "# Security\n\n**Supported versions.** The last one, 0.1.\n";

/// A repository ready to publish 0.1.0.
fn ready() -> Invented {
    let invented = Invented::new(&[
        ("Cargo.toml", MANIFEST),
        ("CHANGELOG.md", CHANGES),
        ("SECURITY.md", SECURITY),
        TEXTS,
        ENGLISH,
        SPANISH,
    ]);
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    invented
}

/// How the host is asked.
type Ask = fn(&str) -> Result<String, Problem>;

const PASSED: &str = r#"[{"conclusion": "success"}]"#;

/// The answer of a host in which everything passed, except the part whose address has these words. It answers only about one
/// commit, and only about a rehearsal of the main branch.
fn answer(address: &str, fails: &str, instead: &str) -> Result<String, Problem> {
    let runs = if !fails.is_empty() && address.contains(fails) {
        instead
    } else if address.contains("/releases") {
        r#"[{"tag_name": "v0.0.9", "draft": false, "prerelease": false, "assets": [{"name": "a", "state": "uploaded", "size": 1, "digest": null}]}, {"tag_name": "v0.1.0", "draft": false, "prerelease": true, "assets": []}]"#
    } else {
        PASSED
    };
    let between = |begins: &str, ends: &str| {
        let middle = address
            .strip_prefix(begins)
            .and_then(|rest| rest.strip_suffix(ends));
        middle
            .is_some_and(|one| one.len() == 40 && one.chars().all(|sign| sign.is_ascii_hexdigit()))
    };
    let host = "repos/invented/invented";
    if between(
        &format!("{host}/commits/"),
        "/check-runs?check_name=ci&filter=latest",
    ) {
        Ok(format!("{{\"check_runs\": {runs}}}"))
    } else if between(
        &format!("{host}/actions/workflows/release.yml/runs?head_sha="),
        "&branch=main&event=push",
    ) {
        Ok(format!("{{\"workflow_runs\": {runs}}}"))
    } else if address.starts_with(&format!("{host}/releases")) {
        Ok(runs.to_owned())
    } else {
        Err(Problem::new(address, "nobody asks for it"))
    }
}

/// What is missing to publish a tag.
fn missing(
    invented: &Invented,
    tag: &str,
    ask: Ask,
) -> Result<Vec<crate::finding::Finding>, Problem> {
    let context = Context {
        ask,
        ..context(Repository::new(invented.repository.root()), Place::Ci)
    };
    let release = Release::read(&context.repository)?;
    check_conditions(&context, &release, tag, &mut |_| Ok(absent()))
}

/// A registry that does not have the image.
fn absent() -> Ended {
    Ended {
        success: false,
        output: String::new(),
        errors: "x: reading manifest 0.1.0 in ghcr.io/invented/invented: manifest unknown"
            .to_owned(),
    }
}

fn all_passed(address: &str) -> Result<String, Problem> {
    answer(address, "", "")
}

#[test]
fn cin_2_1_a_version_that_is_ready_has_nothing_missing() {
    let found = missing(&ready(), "v0.1.0", all_passed).unwrap();
    assert_eq!(told(&found), [""; 0]);
}

/// The host has a release for any tag.
fn any_tag(address: &str) -> Result<String, Problem> {
    let pages = ["v0.1.1", "0.1"].map(|tag| {
        format!(
            "{{\"tag_name\": \"{tag}\", \"draft\": false, \"prerelease\": true, \"assets\": []}}"
        )
    });
    answer(address, "/releases", &format!("[{}]", pages.join(", ")))
}

#[test]
fn cin_2_1_the_tag_is_the_version_of_the_program() {
    let found = missing(&ready(), "v0.1.1", any_tag).unwrap();
    assert_one(&found, &["v0.1.1", "`v0.1.0`", "CIN-2.1"]);
}

/// Git would take a tag called as the branch for the branch.
#[test]
fn cin_2_1_a_tag_called_as_the_main_branch_does_not_take_its_place() {
    let invented = ready();
    invented.commit("feat: another");
    invented.git(&["update-ref", "refs/tags/origin/main", "HEAD"]);
    let found = missing(&invented, "v0.1.0", all_passed).unwrap();
    assert_one(&found, &["not of the main branch"]);
}

#[test]
fn flu_1_5_the_command_that_publishes_asks_about_its_tag() {
    let found = told(&missing(&ready(), "0.1", any_tag).unwrap());
    assert!(found.iter().any(|one| one.contains("FLU-1.5")), "{found:?}");
}

#[test]
fn cin_2_1_a_commit_that_is_not_of_the_main_branch_is_not_published() {
    let invented = ready();
    invented.commit("feat: another");
    let found = missing(&invented, "v0.1.0", all_passed).unwrap();
    assert_one(&found, &["not of the main branch"]);
}

#[test]
fn cin_2_1_without_its_checks_or_its_rehearsal_it_is_not_published() {
    let without_checks: [Ask; 3] = [
        |address| answer(address, "/check-runs", "[]"),
        |address| answer(address, "/check-runs", r#"[{"conclusion": "failure"}]"#),
        |address| answer(address, "/check-runs", r#"[{"conclusion": null}]"#),
    ];
    for ask in without_checks {
        assert_one(&missing(&ready(), "v0.1.0", ask).unwrap(), &["`ci`"]);
    }
    let without_rehearsal = |address: &str| answer(address, "/runs?", "[]");
    let found = missing(&ready(), "v0.1.0", without_rehearsal).unwrap();
    assert_one(&found, &["not rehearsed"]);
}

#[test]
fn cin_2_1_a_host_that_does_not_answer_is_not_taken_as_good() {
    let silent = |address: &str| Err(Problem::new(address, "no answer"));
    assert!(missing(&ready(), "v0.1.0", silent).is_err());
}

#[test]
fn cin_2_2_a_version_whose_image_exists_is_refused_before_building() {
    let invented = ready();
    let context = Context {
        ask: all_passed,
        ..context(Repository::new(invented.repository.root()), Place::Ci)
    };
    let release = Release::read(&context.repository).unwrap();
    let mut has_it = |_: &mut std::process::Command| {
        Ok(Ended {
            success: true,
            ..absent()
        })
    };
    let found = check_conditions(&context, &release, "v0.1.0", &mut has_it).unwrap();
    assert_one(&found, &["ghcr.io/invented/invented:0.1.0", "CIN-2.2"]);
}

#[test]
fn cin_2_2_a_version_that_exists_is_refused() {
    const SENT: &str = r#"[{"tag_name": "v0.1.0", "draft": false, "prerelease": true, "assets": [{"name": "a.zip", "state": "uploaded", "size": 1, "digest": null}]}]"#;
    let published = |address: &str| answer(address, "/releases", SENT);
    let found = missing(&ready(), "v0.1.0", published).unwrap();
    assert_one(&found, &["v0.1.0", "files already", "a.zip", "CIN-2.2"]);
}

#[test]
fn cin_2_1_the_release_of_the_tag_is_a_pre_release_that_the_maintainer_created() {
    let without = |address: &str| answer(address, "/releases", "[]");
    let refused = missing(&ready(), "v0.1.0", without)
        .unwrap_err()
        .to_string();
    assert!(refused.contains("it has 0 releases"), "{refused}");
    let two = |address: &str| {
        let page = r#"{"tag_name": "v0.1.0", "draft": true, "prerelease": true, "assets": []}"#;
        answer(address, "/releases", &format!("[{page}, {page}]"))
    };
    let refused = missing(&ready(), "v0.1.0", two).unwrap_err().to_string();
    assert!(refused.contains("it has 2 releases"), "{refused}");
    let draft = |address: &str| {
        let page = r#"[{"tag_name": "v0.1.0", "draft": true, "prerelease": true, "assets": []}]"#;
        answer(address, "/releases", page)
    };
    assert_one(
        &missing(&ready(), "v0.1.0", draft).unwrap(),
        &["v0.1.0", "published", "CIN-2.1"],
    );
    let whole = |address: &str| {
        let page = r#"[{"tag_name": "v0.1.0", "draft": false, "prerelease": false, "assets": []}]"#;
        answer(address, "/releases", page)
    };
    let found = missing(&ready(), "v0.1.0", whole).unwrap();
    assert_one(&found, &["v0.1.0", "pre-release", "CIN-2.1"]);
}

#[test]
fn cin_2_1_a_version_without_its_notes_is_not_published() {
    let invented = ready();
    invented.write(&[("CHANGELOG.md", "# Changes\n\n## Unreleased\n\nIt starts.\n")]);
    assert_one(
        &missing(&invented, "v0.1.0", all_passed).unwrap(),
        &["CHANGELOG.md", "## 0.1.0"],
    );
    assert_eq!(notes(CHANGES, "0.1.0"), Some("It starts."));
    assert_eq!(notes(CHANGES, "0.0.9"), Some("Other."));
    assert_eq!(notes(CHANGES, "0.1"), None);
    assert_eq!(notes("\n## 0.1.0\n\n## 0.0.9\n\nOther.\n", "0.1.0"), None);
}

/// While it was built, a text that was not there yet stopped nothing.
#[test]
fn txt_1_4_a_version_without_one_of_its_texts_is_not_published() {
    let invented = ready();
    let later = "\n| From 0.2: key | English | Spanish |\n|---|---|---|\n| `check.new` | A | B |\n";
    invented.write(&[(TEXTS.0, &format!("{}{later}", TEXTS.1))]);
    let found = missing(&invented, "v0.1.0", all_passed).unwrap();
    assert_eq!(told(&found), [""; 0]);
    invented.write(&[(ENGLISH.0, &ENGLISH.1.replace("ok =", "other ="))]);
    assert_one(
        &missing(&invented, "v0.1.0", all_passed).unwrap(),
        &[ENGLISH.0, "`check.ok`", "TXT-1.4"],
    );
}

#[test]
fn cin_2_4_the_page_of_security_names_the_version() {
    assert!(supported(SECURITY, "0.1.7").is_none());
    for page in [
        "",
        "0.1",
        "**Supported versions.** None yet.",
        "**Supported versions.** Only 0.10.",
        "**Supported versions.** Only 0.2.\n\nOther: 0.1.",
    ] {
        assert_one(
            &Vec::from_iter(supported(page, "0.1.0")),
            &["CIN-2.4", "0.1"],
        );
    }
}
