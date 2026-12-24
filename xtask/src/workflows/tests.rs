use super::yaml::{Node, read};
use super::{check_robot, check_workflows};
use crate::tests::invented::{assert_one, page, this_repository, told};

const HASH: &str = "3d3c42e5aac5ba805825da76410c181273ba90b1";
const PATH: &str = ".github/workflows/ci.yml";

fn good() -> String {
    format!(
        "\
name: CI
on:
  pull_request:
    types: [opened, closed]
permissions: {{}}
concurrency:
  group: ci-${{{{ github.event.pull_request.number }}}}
  cancel-in-progress: true
jobs:
  linux:
    runs-on: ubuntu-24.04
    timeout-minutes: 10
    permissions:
      contents: read
    steps:
      - uses: actions/checkout@{HASH} # v7
        with:
          persist-credentials: false
      - uses: actions/cache@{HASH}
        with:
          key: a-${{{{ hashFiles('Cargo.lock') }}}}
      - name: Check
        run: |
          cargo xtask check
          echo \"${{{{ github.sha }}}}\"
  others:
    needs: linux
    runs-on: ${{{{ matrix.system }}}}
    timeout-minutes: 10
    strategy:
      matrix:
        system: [macos-15, windows-2025]
"
    )
}

/// What is found after changing one thing of a good workflow.
fn after(from: &str, to: &str) -> Vec<crate::finding::Finding> {
    let content = good();
    assert!(content.contains(from), "{from}");
    check_workflows(&[page(PATH, &content.replace(from, to))])
}

#[test]
fn cin_1_2_a_good_workflow_passes() {
    assert_eq!(told(&check_workflows(&[page(PATH, &good())])), [""; 0]);
}

#[test]
fn cin_1_2_an_action_without_its_hash_is_refused() {
    for version in ["v7", "main", "3d3c42e"] {
        let findings = after(
            &format!("actions/cache@{HASH}"),
            &format!("actions/cache@{version}"),
        );
        assert_one(&findings, &["CIN-1.2", "ci.yml, linux", version, "hash"]);
    }
    assert_one(
        &after(
            "    needs: linux\n",
            &format!("    needs: linux\n    uses: a/b/c.yml@v1\n"),
        ),
        &["others", "a/b/c.yml@v1"],
    );
}

#[test]
fn cin_1_2_wider_permissions_are_refused() {
    assert_one(
        &after("contents: read", "contents: write"),
        &["CIN-1.2", "linux", "`contents`"],
    );
    assert_one(
        &after("permissions: {}", "permissions: write-all"),
        &["CIN-1.2", "write-all"],
    );
    assert_one(
        &after("permissions: {}\n", ""),
        &["CIN-1.2", "does not say its permissions"],
    );
    assert_one(
        &after("contents: read", "issues: write"),
        &["CIN-1.2", "`issues`"],
    );
}

#[test]
fn cin_1_2_a_change_from_outside_reaches_no_secret() {
    let secret = after("cargo xtask check", "echo ${{ secrets.KEY }}");
    assert_one(&secret, &["CIN-1.2", "secret"]);
    let target = after("  pull_request:", "  pull_request_target:\n  pull_request:");
    assert_one(&target, &["CIN-1.2", "pull_request_target"]);
    let title = after(
        "cargo xtask check",
        "echo ${{ github.event.pull_request.title }}",
    );
    assert_one(
        &title,
        &["CIN-1.2", "linux", "github.event.pull_request.title", "env"],
    );
    assert_one(
        &after("persist-credentials: false", "fetch-depth: 0"),
        &["CIN-1.2", "leaves its key"],
    );
}

#[test]
fn tst_2_2_nothing_is_repeated_or_hidden() {
    let hidden = after(
        "    timeout-minutes: 10\n    permissions",
        "    timeout-minutes: 10\n    continue-on-error: true\n    permissions",
    );
    assert_one(&hidden, &["TST-2.2", "linux", "continue-on-error"]);
    assert_one(
        &after("cargo xtask check", "cargo xtask check || true"),
        &["TST-2.2", "linux"],
    );
    assert_one(
        &after("cargo xtask check", "cargo nextest run --retries 2"),
        &["TST-2.2", "retries"],
    );
}

#[test]
fn flu_1_7_each_run_is_limited_and_gives_way() {
    assert_one(
        &after("cancel-in-progress: true", "cancel-in-progress: false"),
        &["FLU-1.7", "earlier run"],
    );
    assert_one(
        &after("types: [opened, closed]", "types: [opened]"),
        &["FLU-1.7", "closed"],
    );
    assert_one(
        &after(
            "    timeout-minutes: 10\n    permissions",
            "    permissions",
        ),
        &["FLU-1.7", "linux", "limit of time"],
    );
    assert_one(
        &after(
            "timeout-minutes: 10\n    permissions",
            "timeout-minutes: 360\n    permissions",
        ),
        &["FLU-1.7", "limit of time"],
    );
    assert_one(
        &after("    needs: linux\n", ""),
        &["FLU-1.7", "others", "after Linux"],
    );
    assert_one(
        &after("hashFiles('Cargo.lock')", "github.sha"),
        &["FLU-1.7", "linux", "Cargo.lock"],
    );
}

#[test]
fn cin_1_2_what_cannot_be_read_is_refused_and_not_guessed() {
    for (text, line) in [
        ("a: &b c", 1),
        ("a:\n  b: {c: d}", 2),
        ("a: 1\n  b: 2", 2),
        ("a: 1\na: 2", 2),
        ("a: \"b\\n\"", 1),
        ("a\n", 1),
        ("- a\nb: c", 2),
    ] {
        let findings = check_workflows(&[page(PATH, text)]);
        assert_one(&findings, &["CIN-1.2", &format!("line {line}")]);
    }
}

#[test]
fn a_workflow_is_read_by_its_spaces() {
    let text = "# one\non: push # two\nlist:\n- a: 1\n  b: 'x # y'\n-\n  - c\nblock: |\n  one\n\n    two\nempty:\nlast: [a, \"b\"]\n";
    let node = read(text).unwrap();
    let get = |key: &str| node.get(key).unwrap();
    assert_eq!(get("on"), &Node::Text("push".to_owned()));
    assert_eq!(
        get("list").items()[0].get("b").and_then(Node::text),
        Some("x # y")
    );
    assert_eq!(get("list").items()[1].items()[0].text(), Some("c"));
    assert_eq!(get("block").text(), Some("one\n\ntwo\n"));
    assert_eq!(get("empty").text(), Some(""));
    assert!(get("last").has("b") && !get("last").has("c") && node.has("on"));
}

const ROBOT: &str = "\
version: 2
updates:
  - package-ecosystem: cargo
    directory: /
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
";

#[test]
fn tec_4_4_the_robot_looks_each_week_and_cannot_merge() {
    let robot = |content: &str| page(".github/dependabot.yml", content);
    assert!(check_robot(&[robot(ROBOT)]).is_empty());
    assert_one(&check_robot(&[]), &["TEC-4.4", "does not exist"]);
    assert_one(
        &check_robot(&[robot(&ROBOT.replacen("weekly", "monthly", 1))]),
        &["TEC-4.4", "cargo"],
    );
    assert_one(
        &check_robot(&[robot(&ROBOT.replace("github-actions", "npm"))]),
        &["TEC-4.4", "github-actions"],
    );
    assert_one(
        &check_robot(&[robot(&ROBOT.replacen("days: 7", "days: 3", 1))]),
        &["TEC-4.2", "cargo"],
    );
    let merges = page(
        PATH,
        "jobs:\n  a:\n    steps:\n      - run: gh pr merge --auto",
    );
    assert_one(
        &check_robot(&[robot(ROBOT), merges]),
        &["TEC-4.4", "ci.yml:4", "maintainer"],
    );
}

#[test]
fn cin_1_2_the_workflows_of_this_repository_pass() {
    let pages = this_repository().pages().unwrap();
    assert!(pages.iter().any(|page| page.path == PATH));
    assert_eq!(told(&check_workflows(&pages)), [""; 0]);
    assert_eq!(told(&check_robot(&pages)), [""; 0]);
}
