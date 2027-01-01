//! How a version is published (CIN-1.3, CIN-2), looked at in its workflow.

use super::super::yaml::{Node, read};
use super::super::{names_secrets, steps};
use super::PATH;
use crate::tests::invented::this_repository;

const RELEASE: &str = ".github/workflows/release.yml";
const COMPILER: &str = "python3 xtask/downloads.py compiler";

fn workflow(path: &str) -> Node {
    read(&this_repository().read(path).unwrap()).unwrap()
}

fn job<'a>(workflow: &'a Node, name: &str) -> &'a Node {
    workflow.get("jobs").unwrap().get(name).unwrap()
}

/// Every job that has to pass before this one begins, at any distance.
fn before<'a>(workflow: &'a Node, name: &str) -> Vec<&'a str> {
    let needs = job(workflow, name).get("needs").map(Node::names);
    let mut before = needs.unwrap_or_default();
    for one in before.clone() {
        before.extend(self::before(workflow, one));
    }
    before.sort_unstable();
    before.dedup();
    before
}

/// The commands of a job, in their order.
fn commands<'a>(workflow: &'a Node, name: &str) -> Vec<&'a str> {
    let steps = steps(job(workflow, name)).iter();
    steps.filter_map(|step| step.get("run")?.text()).collect()
}

#[test]
fn cin_2_1_a_version_is_rehearsed_whole_in_a_change_and_in_the_main_branch() {
    let release = workflow(RELEASE);
    let on = release.get("on").unwrap();
    assert!(
        on.get("pull_request")
            .unwrap()
            .get("branches")
            .unwrap()
            .has("main")
    );
    let push = on.get("push").unwrap();
    assert!(push.get("branches").unwrap().has("main"));
    assert_eq!(push.get("tags").unwrap().names(), ["v*"]);
    // What prepares a version is one of these, so the rehearsal is of the very commit that receives the tag.
    for file in [
        "Cargo.toml",
        "SECURITY.md",
        RELEASE,
        "architecture/downloads.toml",
        "xtask/downloads.py",
    ] {
        assert!(push.get("paths").unwrap().has(file), "{file}");
    }
    assert_eq!(before(&release, "files"), ["linux", "ready", "systems"]);
    let everything = ["files", "linux", "ready", "sign", "signed", "systems"];
    assert_eq!(before(&release, "publish"), everything);
}

#[test]
fn cin_2_1_a_job_that_fails_stops_every_one_after_it() {
    let release = workflow(RELEASE);
    for (name, job) in release.get("jobs").unwrap().entries() {
        let condition = job.get("if").and_then(Node::text).unwrap_or_default();
        for passes in ["always", "failure", "cancelled", "!"] {
            let word = format!("{passes}(");
            assert!(!condition.contains(&word), "{name}: {condition}");
        }
        assert!(
            name == "ready" || before(&release, name).contains(&"ready"),
            "{name}"
        );
    }
    let commands = commands(&release, "ready");
    assert_eq!(commands.last(), Some(&"cargo xtask release ready \"$TAG\""));
}

#[test]
fn del_3_2_every_program_is_tried_and_built_twice_before_it_is_packed() {
    let release = workflow(RELEASE);
    for name in ["linux", "systems"] {
        let commands = commands(&release, name);
        for command in [
            "cargo xtask release build ../build",
            "cargo xtask release build ../again",
            "cargo xtask release compare ../build ../again",
            "cargo xtask release try ../build ../installation",
        ] {
            assert!(commands.contains(&command), "{name}: {command}");
        }
        // What is published does not come from a cache, that another run may have changed.
        let uses = steps(job(&release, name)).iter();
        let mut uses = uses.filter_map(|step| step.get("uses")?.text());
        assert!(!uses.any(|action| action.contains("cache")), "{name}");
    }
}

#[test]
fn cin_2_1_it_publishes_everything_or_nothing() {
    let release = workflow(RELEASE);
    let commands = commands(&release, "publish");
    assert_eq!(commands.len(), 4, "{commands:#?}");
    assert_eq!(commands[..2], [COMPILER, "cargo xtask release"]);
    assert!(commands[2].starts_with("skopeo login ghcr.io "));
    assert_eq!(commands[3], "cargo xtask release send release images");
}

/// The libraries run code when they are built, and whoever sends has two keys that write.
#[test]
fn cin_1_2_what_sends_is_built_before_any_key_is_at_hand() {
    let release = workflow(RELEASE);
    for name in ["ready", "publish"] {
        let steps = steps(job(&release, name));
        let has_a_key = |step: &&Node| {
            step.texts()
                .iter()
                .any(|(_, text)| text.contains("github.token"))
        };
        let runs = |step: &&Node| step.get("run").is_some();
        let first: Vec<_> = steps.iter().filter(runs).take(2).collect();
        let commands = first.iter().filter_map(|step| step.get("run")?.text());
        assert_eq!(
            commands.collect::<Vec<_>>(),
            [COMPILER, "cargo xtask release"]
        );
        assert!(
            !first.iter().any(has_a_key) && steps.iter().any(|step| has_a_key(&step)),
            "{name}"
        );
        assert!(job(&release, name).get("env").is_none(), "{name}");
    }
}

/// A signature stays for ever in a public register, so the approval goes before it, and there is no other.
#[test]
fn del_1_5_the_maintainer_approves_before_anything_that_cannot_be_undone() {
    let release = workflow(RELEASE);
    let jobs = release.get("jobs").unwrap().entries().iter();
    let mut waits = Vec::new();
    let mut writes = Vec::new();
    for (name, job) in jobs {
        if let Some(environment) = job.get("environment") {
            waits.push((name.as_str(), environment.text().unwrap()));
        }
        let permissions = job.get("permissions").map_or(&[][..], Node::entries).iter();
        if permissions
            .clone()
            .any(|(_, level)| level.text() == Some("write"))
        {
            writes.push(name.as_str());
        }
    }
    assert_eq!(waits, [("sign", "release")]);
    assert_eq!(writes, ["sign", "publish"]);
    assert!(before(&release, "publish").contains(&"sign"));
}

#[test]
fn del_1_1_the_checker_looks_at_the_files_before_they_are_signed_and_after() {
    let release = workflow(RELEASE);
    for (name, signed) in [("files", "unsigned"), ("signed", "signed")] {
        let check = format!("cargo xtask release check checker/ornis-delivery release {signed}");
        assert!(commands(&release, name).contains(&check.as_str()), "{name}");
    }
}

/// It stops a rehearsal as it stops a tag: its step has no condition.
#[test]
fn del_1_1_the_signer_is_looked_at_before_the_approval() {
    let release = workflow(RELEASE);
    let steps = steps(job(&release, "files")).iter();
    let text = |step: &Node, key: &str| step.get(key).and_then(Node::text).map(str::to_owned);
    let looks: Vec<_> = steps
        .filter(|step| text(step, "run").is_some_and(|run| run.contains("release signer ")))
        .map(|step| (text(step, "if"), text(step, "run").unwrap()))
        .collect();
    let order = "cargo xtask release signer checker/ornis-delivery release";
    assert_eq!(looks, [(None, order.to_owned())]);
    assert!(before(&release, "sign").contains(&"files"));
}

/// Before signing and after, it is the same file of the list, and the same program compares it before opening it (TEC-3.7).
#[test]
fn tec_3_6_both_jobs_use_the_same_checker_fixed_by_its_sha_256() {
    let release = workflow(RELEASE);
    for (name, asked) in [
        ("files", "ornis-delivery"),
        ("signed", "compiler ornis-delivery"),
    ] {
        let commands = commands(&release, name);
        let of_the_checker = commands.iter().filter(|one| one.contains("ornis-"));
        let of_the_checker: Vec<_> = of_the_checker.collect();
        let brings = format!("python3 xtask/downloads.py {asked}");
        assert_eq!(*of_the_checker[0], brings, "{name}");
        // Everything else runs what it brought.
        for command in &of_the_checker[1..] {
            assert!(command.starts_with("cargo xtask release "), "{command}");
        }
    }
}

#[test]
fn tec_1_1_the_program_is_started_in_an_image_with_nothing_else() {
    let release = workflow(RELEASE);
    let commands = commands(&release, "files");
    let place = |command: &str| commands.iter().position(|one| *one == command).unwrap();
    let packs = place("cargo xtask release assemble builds release");
    assert!(packs < place("cargo xtask release contain release"));
}

/// What `contain` looks at is only seen in the workflow, with the image itself.
#[test]
fn del_1_3_the_order_that_starts_the_image_goes_before_signing() {
    let release = workflow(RELEASE);
    let contains = "cargo xtask release contain release";
    assert!(commands(&release, "files").contains(&contains));
    assert!(before(&release, "sign").contains(&"files"));
}

#[test]
fn cin_1_3_each_file_is_signed_by_the_workflow_and_by_no_key() {
    let release = workflow(RELEASE);
    let sign = job(&release, "sign");
    let files = sign.get("strategy").unwrap().get("matrix").unwrap();
    let files = files.get("file").and_then(Node::text);
    assert_eq!(files, Some("${{ fromJSON(needs.files.outputs.list) }}"));
    let signs = steps(sign).iter().find(|step| {
        let uses = step.get("uses").and_then(Node::text).unwrap_or_default();
        uses.starts_with("actions/attest-build-provenance@")
    });
    // One bundle has one file, as C6 asks.
    let subject = signs.unwrap().get("with").unwrap().get("subject-path");
    assert_eq!(
        subject.and_then(Node::text),
        Some("release/${{ matrix.file }}")
    );
}

#[test]
fn cin_1_3_no_key_is_kept_among_the_secrets() {
    let pages = this_repository().pages().unwrap();
    let workflows = pages
        .iter()
        .filter(|page| page.path.starts_with(".github/workflows/"));
    let mut seen: usize = 0;
    for page in workflows {
        let content = read(&page.content).unwrap();
        assert!(!names_secrets(&content), "{}", page.path);
        seen += 1;
    }
    assert!(seen > 4 && !names_secrets(&workflow(PATH)));
}

#[test]
fn del_4_4_the_night_run_begins_when_no_other_module_does() {
    // The hours that the platform had taken on 2026-12-26, in its table of nightly runs (DEP-4.3 of `ornis`).
    const TAKEN: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let night = workflow(".github/workflows/night.yml");
    let schedule = night.get("on").unwrap().get("schedule").unwrap();
    let cron = schedule.items()[0].get("cron").unwrap().text().unwrap();
    let [minute, hour, "*", "*", "*"] = cron.split(' ').collect::<Vec<_>>()[..] else {
        panic!("{cron}");
    };
    assert!(minute != "0" && !TAKEN.contains(&hour), "{cron}");
}
