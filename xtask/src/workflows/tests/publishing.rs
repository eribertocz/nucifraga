//! What only the workflow of the release may do, and with which tools (CIN-1.2, CIN-1.3, TEC-3.6).

use super::super::check_workflows;
use super::super::yaml::{Node, read};
use super::HASH;
use crate::finding::Finding;
use crate::tests::invented::{assert_one, page, this_repository, told};

const RELEASE: &str = ".github/workflows/release.yml";

/// The real workflow of the release after changing something in it, everywhere.
fn after(from: &str, to: &str) -> Vec<Finding> {
    let content = this_repository().read(RELEASE).unwrap();
    assert!(content.contains(from), "{from}");
    check_workflows(&[page(RELEASE, &content.replace(from, to))])
}

#[test]
fn cin_1_2_only_the_jobs_that_sign_and_publish_may_write() {
    let content = this_repository().read(RELEASE).unwrap();
    let workflow = read(&content).unwrap();
    let mut writes = Vec::new();
    for (name, job) in workflow.get("jobs").unwrap().entries() {
        for (permission, level) in job.get("permissions").map_or(&[][..], Node::entries) {
            if level.text() == Some("write") {
                writes.push(format!("{name} {permission}"));
            }
        }
    }
    let expected = [
        "sign attestations",
        "sign id-token",
        "publish contents",
        "publish packages",
    ];
    assert_eq!(writes, expected);
    // The same permission in any other job, and any other one in these, is refused.
    for permission in [
        "contents",
        "packages",
        "id-token",
        "attestations",
        "actions",
    ] {
        let asks = |job: &str| {
            let begins = format!("\n  {job}:\n");
            let (before, rest) = content.split_once(&begins).unwrap();
            let rest = rest.replacen(
                "    permissions:\n",
                &format!("    permissions:\n      {permission}: write\n"),
                1,
            );
            // Where the job had it already to read, that line goes.
            let rest = rest.replacen(&format!("      {permission}: read\n"), "", 1);
            check_workflows(&[page(RELEASE, &format!("{before}{begins}{rest}"))])
        };
        let asked = format!("`{permission}`");
        for job in ["ready", "linux", "systems", "files", "signed"] {
            // The second one says that it also writes without a tag.
            let findings = told(&asks(job));
            let place = format!("release.yml, {job}: ");
            assert_eq!(findings.len(), 2, "{findings:#?}");
            assert!(findings.iter().all(|one| one.contains(&place)));
            assert!(findings[0].contains(&asked) && findings[0].contains("CIN-1.2"));
            assert!(findings[1].contains("CIN-2.1"));
        }
    }
    let content = content.replace("      id-token: write\n", "      actions: write\n");
    let findings = check_workflows(&[page(RELEASE, &content)]);
    assert_one(&findings, &["CIN-1.2", "sign", "`actions`"]);
}

#[test]
fn cin_1_2_the_same_jobs_in_another_workflow_may_not_write() {
    let content = this_repository().read(RELEASE).unwrap();
    let findings = check_workflows(&[page(".github/workflows/other.yml", &content)]);
    let writes = told(&findings);
    let writes = writes
        .iter()
        .filter(|one| one.contains("permission to write"));
    assert_eq!(writes.count(), 4);
}

#[test]
fn cin_2_1_what_writes_runs_only_for_a_tag() {
    let only = "    if: github.ref_type == 'tag'\n    needs:";
    assert_eq!(told(&after(only, only)), [""; 0]);
    let findings = told(&after(only, "    needs:"));
    assert_eq!(findings.len(), 2, "{findings:#?}");
    assert!(findings.iter().all(|one| one.contains("CIN-2.1")));
    let other = "    if: github.ref_type == 'tag' || true\n    needs:";
    assert_eq!(after(only, other).len(), 2);
}

#[test]
fn tec_3_6_another_action_or_another_tool_is_refused() {
    let action = after(
        "- run: python3 xtask/downloads.py compiler musl",
        &format!("- uses: a/b@{HASH}\n      - run: python3 xtask/downloads.py compiler musl"),
    );
    assert_one(&action, &["TEC-3.6", "linux", "a/b"]);
    for command in [
        "pip install a",
        "curl https://example.com",
        "cargo install a",
        "./a",
    ] {
        let findings = after("plutil -lint first/packaging/nucifraga.plist", command);
        assert_one(&findings, &["TEC-3.6", "systems", command]);
    }
    let package = after("musl-tools\n", "musl-tools a\n");
    assert_one(&package, &["TEC-3.6", "linux", "`a`"]);
}

#[test]
fn tec_3_6_an_action_without_its_commit_is_refused() {
    let commit = "@4d101475d8b20a2381f78447822ac1eab6504dd8";
    let findings = after(commit, "@v4.2.2");
    assert_one(
        &findings,
        &["sign", "attest-build-provenance@v4.2.2", "hash"],
    );
}

#[test]
fn tec_3_6_a_program_that_is_downloaded_is_compared_with_its_sha_256() {
    // Both jobs that use the checker: to look at the files before signing them, and after.
    for (job, asked) in [
        ("files", "ornis-delivery"),
        ("signed", "compiler ornis-delivery"),
    ] {
        for without in [
            "gh release download v0.2.3 --repo eribertocz/ornis",
            "tar --extract --file ornis.tar.gz",
            "rustup target add x86_64-unknown-linux-musl",
        ] {
            let line = format!("- run: python3 xtask/downloads.py {asked}\n");
            let findings = after(&line, &format!("- run: {without}\n"));
            assert_one(&findings, &["TEC-3.6", job, without]);
        }
    }
}
