mod kept;
mod publishing;
mod release;

use std::collections::{BTreeMap, BTreeSet};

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
      - run: cargo xtask check
      - name: Tell
        run: |
          cargo test
          echo \"$COMMIT\"
        env:
          COMMIT: ${{{{ github.sha }}}}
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
            "    needs: linux\n    uses: a/b/c.yml@v1\n",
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
    let secret = after("COMMIT: ${{ github.sha }}", "COMMIT: ${{ secrets.KEY }}");
    assert_one(&secret, &["CIN-1.2", "secret"]);
    let target = after("  pull_request:", "  pull_request_target:\n  pull_request:");
    assert_one(&target, &["CIN-1.2", "pull_request_target"]);
    let title = after("cargo test", "echo ${{ github.event.pull_request.title }}");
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
        &after("cargo test", "cargo test || :"),
        &["TST-2.2", "linux", "hides"],
    );
    assert_one(
        &after("cargo test", "cargo nextest run --retries 2"),
        &["TST-2.2", "retries"],
    );
}

#[test]
fn cin_1_2_only_these_events_are_admitted() {
    for event in ["issue_comment", "workflow_run", "workflow_dispatch"] {
        let findings = after(
            "  pull_request:\n",
            &format!("  {event}:\n  pull_request:\n"),
        );
        assert_one(&findings, &["CIN-1.2", event]);
    }
    let schedule = "on:\n  schedule:\n    - cron: a\npermissions: {}\njobs: {}\n";
    assert!(check_workflows(&[page(PATH, schedule)]).is_empty());
    assert_one(
        &check_workflows(&[page(
            PATH,
            &schedule.replace("on:\n  schedule:\n    - cron: a", "on: [push, delete]"),
        )]),
        &["`delete`"],
    );
}

#[test]
fn cin_1_2_a_secret_is_seen_in_any_of_its_forms() {
    for form in ["${{ secrets['KEY'] }}", "${{ toJSON(secrets) }}"] {
        assert_one(
            &after("COMMIT: ${{ github.sha }}", &format!("COMMIT: {form}")),
            &["CIN-1.2", "a secret"],
        );
    }
    let inherits = after(
        "    needs: linux\n",
        "    needs: linux\n    secrets: inherit\n",
    );
    assert_one(&inherits, &["CIN-1.2", "a secret"]);
}

#[test]
fn cin_1_2_a_command_holds_no_expression() {
    for form in [
        "env.TITLE",
        "github.event['comment']['body']",
        "toJSON(github.event)",
        "github.sha",
    ] {
        let findings = after("cargo test\n", &format!("cargo test ${{{{ {form} }}}}\n"));
        assert_one(&findings, &["CIN-1.2", form, "env"]);
    }
    let script = after(
        "          persist-credentials: false\n",
        "          persist-credentials: false\n          script: a(${{ github.event.comment.body }})\n",
    );
    assert_one(&script, &["CIN-1.2", "github.event.comment.body"]);
}

#[test]
fn cin_1_2_an_image_without_its_hash_is_refused() {
    for image in [
        "    container: node:latest\n",
        "    services:\n      a:\n        image: node:latest\n",
        "    container:\n      image: node:latest\n",
    ] {
        assert_one(
            &after("    needs: linux\n", &format!("    needs: linux\n{image}")),
            &["CIN-1.2", "node:latest"],
        );
    }
    let fixed = format!(
        "    needs: linux\n    container: node@sha256:{}\n",
        "a".repeat(64)
    );
    assert!(after("    needs: linux\n", &fixed).is_empty());
}

#[test]
fn tst_2_2_a_step_that_checks_has_only_that_line() {
    for run in [
        "|\n          set +e\n          cargo xtask check\n          echo done",
        "|\n          if ! cargo xtask check; then echo; fi",
        "|\n          cargo xtask check\n          echo done",
        "cd a; cargo xtask check",
    ] {
        let findings = told(&after(
            "      - run: cargo xtask check\n",
            &format!("      - run: {run}\n"),
        ));
        assert!(
            findings
                .iter()
                .any(|one| one.contains("TST-2.2") && one.contains("only that line")),
            "{run}: {findings:?}"
        );
    }
    assert!(
        after(
            "      - run: cargo xtask check\n",
            "      - run: cargo xtask check lints tests\n"
        )
        .is_empty()
    );
    for hides in ["set +e", "cargo test | tee a"] {
        assert_one(
            &after("cargo test\n", &format!("{hides}\n")),
            &["TST-2.2", "hides a failure"],
        );
    }
    assert_one(
        &after(
            "cargo xtask check\n",
            "cargo xtask check tests | tee tests.txt\n",
        ),
        &["TST-2.2", "hides a failure"],
    );
}

#[test]
fn tst_2_2_a_step_does_not_choose_its_shell() {
    for shell in ["bash {0}", "bash", "sh", "\"bash {0}\""] {
        let of_step = after(
            "      - name: Tell\n",
            &format!("      - name: Tell\n        shell: {shell}\n"),
        );
        assert_one(&of_step, &["TST-2.2", "ci.yml", "`shell`", "first failure"]);
    }
    let with_a_capital = after(
        "    needs: linux\n",
        "    needs: linux\n    defaults:\n      run:\n        Shell: bash {0}\n",
    );
    assert_one(&with_a_capital, &["TST-2.2", "`shell`"]);
    let of_job = after(
        "    needs: linux\n",
        "    needs: linux\n    defaults:\n      run:\n        shell: bash {0}\n",
    );
    assert_one(&of_job, &["TST-2.2", "`shell`"]);
    let of_all = after(
        "permissions: {}\n",
        "permissions: {}\ndefaults:\n  run:\n    shell: bash {0}\n",
    );
    assert_one(&of_all, &["TST-2.2", "`shell`"]);
}

/// The shell of Windows goes on after a program that fails, and only the last one counts.
#[test]
fn tst_2_2_a_step_that_may_run_outside_linux_has_only_one_command() {
    let step = |system: &str, run: &str| {
        let job = format!("    runs-on: {system}\n    steps:\n      - run: {run}\n");
        after("    runs-on: ${{ matrix.system }}\n", &job)
    };
    let several =
        "|\n          git config a b\n          cargo test --workspace\n          echo done";
    for system in ["${{ matrix.system }}", "windows-2025", "[self-hosted, a]"] {
        for run in [several, "cargo test; echo done"] {
            assert_one(
                &step(system, run),
                &["TST-2.2", "others", "one command", "Linux"],
            );
        }
        assert!(step(system, "cargo test").is_empty(), "{system}");
        assert!(step(system, "|\n          cargo test").is_empty());
    }
    assert!(step("ubuntu-24.04-arm", several).is_empty());
}

/// `bash -e` does not see the failure of what is left behind, nor that of the left of `&&`.
#[test]
fn tst_2_2_a_command_is_not_left_behind() {
    for run in [
        "cargo test & echo done",
        "cargo test& echo done",
        "cargo test &",
        "cargo test 2>&1& echo done",
        "cargo test \\&& echo done",
        "cargo test && echo done",
    ] {
        for (from, to) in [
            ("cargo test\n", format!("{run}\n")),
            (
                "    runs-on: ${{ matrix.system }}\n",
                format!("    runs-on: windows-2025\n    steps:\n      - run: {run}\n"),
            ),
        ] {
            assert_one(&after(from, &to), &["TST-2.2", "`&`", "may hide a failure"]);
        }
    }
    assert!(after("cargo test\n", "cargo test > a.txt 2>&1\n").is_empty());
}

#[test]
fn tst_2_2_a_key_with_a_capital_is_refused() {
    let command = "      - run: cargo xtask check\n";
    for step in ["Run: cargo test", "RUN: cargo test", "Uses: a/b@v1"] {
        let key = step.split_once(':').unwrap().0;
        assert_one(
            &after(command, &format!("      - {step}\n")),
            &["TST-2.2", "linux", &format!("`{key}`"), "capital"],
        );
    }
    for job in ["Steps:\n      - run: a", "Continue-On-Error: true"] {
        let key = job.split_once(':').unwrap().0;
        assert_one(
            &after(
                "    needs: linux\n",
                &format!("    needs: linux\n    {job}\n"),
            ),
            &["TST-2.2", "others", &format!("`{key}`"), "capital"],
        );
    }
    let of_env = after("COMMIT: ${{ github.sha }}", "RUN: ${{ github.sha }}");
    assert!(of_env.is_empty());
    let with = "          persist-credentials: false\n";
    assert!(after(with, &format!("{with}          Name: a\n")).is_empty());
}

#[test]
fn tst_2_2_nothing_is_tried_again_in_a_loop() {
    for run in [
        "until cargo test; do sleep 1; done",
        "for i in 1 2 3; do cargo test; done",
        "cd a; while true; do cargo test; done",
    ] {
        assert_one(
            &after("cargo test\n", &format!("{run}\n")),
            &["TST-2.2", "linux", "once"],
        );
    }
    assert!(after("cargo test\n", "echo what is for you\n").is_empty());
}

/// Changing what decides is seen here: the job waits for all the others, its command is this one, and the others have
/// only these conditions.
#[test]
fn flu_3_1_the_job_that_decides_waits_for_every_other_one() {
    let ci = read(&this_repository().read(PATH).unwrap()).unwrap();
    let jobs = ci.get("jobs").unwrap();
    let decides = jobs.get("ci").unwrap();
    let mut others = jobs.names();
    others.retain(|name| *name != "ci");
    assert_eq!(decides.get("needs").unwrap().names(), others);
    let open = "github.event.action != 'closed'";
    let conditions: Vec<_> = jobs
        .entries()
        .iter()
        .map(|(name, job)| (name.as_str(), job.get("if").and_then(Node::text)))
        .collect();
    assert_eq!(
        conditions,
        [
            ("text", Some(open)),
            ("host", Some(open)),
            ("linux", Some("needs.text.outputs.builds == 'true'")),
            ("platforms", None),
            ("intel", None),
            ("storage", None),
            ("power", None),
            ("travel", None),
            ("ci", Some("always() && github.event.action != 'closed'")),
        ]
    );
    let [step] = decides.get("steps").unwrap().items() else {
        panic!("it has one step")
    };
    let command = "case \"$TEXT $HOST $BUILDS $LINUX $PLATFORMS $INTEL $STORAGE $POWER $TRAVEL\" in\n\"success success true success success success success success success\") ;;\n\"success success false skipped skipped skipped skipped skipped skipped\") ;;\n*) exit 1 ;;\nesac\n";
    assert_eq!(
        step.get("run").and_then(Node::text).map(str::trim),
        Some(command.trim())
    );
    let values = step.get("env").unwrap().texts();
    assert_eq!(
        values,
        [
            ("TEXT", "${{ needs.text.result }}"),
            ("HOST", "${{ needs.host.result }}"),
            ("BUILDS", "${{ needs.text.outputs.builds }}"),
            ("LINUX", "${{ needs.linux.result }}"),
            ("PLATFORMS", "${{ needs.platforms.result }}"),
            ("INTEL", "${{ needs.intel.result }}"),
            ("STORAGE", "${{ needs.storage.result }}"),
            ("POWER", "${{ needs.power.result }}"),
            ("TRAVEL", "${{ needs.travel.result }}"),
        ]
    );
    let change = read(
        &this_repository()
            .read(".github/workflows/change.yml")
            .unwrap(),
    )
    .unwrap();
    let jobs = change.get("jobs").unwrap();
    assert_eq!(jobs.names(), ["change"]);
    assert_eq!(
        jobs.get("change").unwrap().get("if").and_then(Node::text),
        Some(open)
    );
}

/// What each machine runs, in whichever of its jobs: dividing one leaves nothing out and repeats nothing but bringing the
/// compiler, once in each job (TEC-3.7). The two that take
/// more than their time have `power` in a job apart, and macOS Intel the tests of the storage in another one.
#[test]
fn cin_1_6_every_machine_runs_each_of_its_checks() {
    const COMPILER: &str = "python3 xtask/downloads.py compiler";
    const DENY: &str = "python3 xtask/downloads.py cargo-deny";
    const PLATFORM: &str = "cargo xtask check lints tests libraries storage";
    const INTEL: [&str; 2] = [
        "cargo xtask check lints tests libraries",
        "cargo xtask check storage",
    ];
    const TRAVEL: &str = "cargo bench --locked --package nucifraga-store --bench travel -- make ../../travel ../../own ../../target/debug/nucifraga";
    const POWER: [&str; 2] = [
        "cargo bench --locked --package nucifraga-store --bench power",
        "cargo clippy --locked --package nucifraga-store --bench power -- --deny warnings",
    ];
    let ci = read(&this_repository().read(PATH).unwrap()).unwrap();
    let mut runs = BTreeMap::<&str, Vec<&str>>::new();
    let mut apart = BTreeSet::new();
    for name in ["linux", "platforms", "intel", "storage", "power"] {
        let job = ci.get("jobs").unwrap().get(name).unwrap();
        let systems = match job.get("runs-on").and_then(Node::text).unwrap() {
            "${{ matrix.system }}" => {
                let matrix = job.get("strategy").unwrap().get("matrix").unwrap();
                assert_eq!(matrix.keys(), ["system"]);
                matrix.get("system").unwrap().names()
            }
            system => vec![system],
        };
        for step in job.get("steps").unwrap().items() {
            let command = step.get("run").and_then(Node::text).unwrap_or_default();
            if !command.starts_with("cargo ") && !command.starts_with("python3 ") {
                continue;
            }
            for system in &systems {
                let holds = match step.get("if").and_then(Node::text) {
                    None => true,
                    Some("runner.os == 'Linux'") => system.starts_with("ubuntu"),
                    Some("matrix.system != 'windows-2025'") => *system != "windows-2025",
                    Some(other) => panic!("a condition that this test does not know: {other}"),
                };
                if holds {
                    runs.entry(system).or_default().push(command);
                    if name == "power" {
                        apart.insert(*system);
                    }
                }
            }
        }
    }
    let with_power = |others: &[&'static str]| {
        let mut all: Vec<_> = others.iter().chain(&POWER).copied().collect();
        all.sort_unstable();
        all
    };
    runs.values_mut()
        .for_each(|commands| commands.sort_unstable());
    assert_eq!(apart, BTreeSet::from(["macos-15-intel", "windows-2025"]));
    assert_eq!(
        runs,
        BTreeMap::from([
            (
                "ubuntu-24.04",
                with_power(&[
                    COMPILER,
                    DENY,
                    "cargo xtask check lints versions advisories",
                    "cargo xtask check tests storage libraries",
                    "cargo xtask check measures",
                    TRAVEL,
                ])
            ),
            (
                "ubuntu-24.04-arm",
                with_power(&[COMPILER, DENY, PLATFORM, TRAVEL])
            ),
            ("macos-15", with_power(&[COMPILER, PLATFORM, TRAVEL])),
            (
                "macos-15-intel",
                with_power(&[COMPILER, COMPILER, COMPILER, INTEL[0], INTEL[1], TRAVEL])
            ),
            (
                "windows-2025",
                with_power(&[COMPILER, COMPILER, PLATFORM, TRAVEL])
            ),
        ])
    );
}

/// A step with a condition may not run, and one that goes on after a failure decides nothing.
#[test]
fn cin_1_1_the_steps_that_check_have_no_condition() {
    for name in ["ci", "change"] {
        let workflow = read(
            &this_repository()
                .read(&format!(".github/workflows/{name}.yml"))
                .unwrap(),
        )
        .unwrap();
        for (_, job) in workflow.get("jobs").unwrap().entries() {
            for step in job.get("steps").unwrap().items() {
                let run = step.get("run").and_then(Node::text).unwrap_or_default();
                assert!(
                    !run.contains("xtask check") || step.get("if").is_none(),
                    "{run}"
                );
            }
        }
    }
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
            "timeout-minutes: 91\n    permissions",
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
