//! What the workflows of this repository have today and would lose without anybody seeing it.

use std::collections::BTreeMap;

use super::super::yaml::{Node, read};
use super::super::{FOLDER, steps};
use crate::tests::invented::this_repository;

/// How long each job may take, in minutes. A wider limit, or a new job, is written here too, so that whoever reviews it
/// sees it.
const LIMITS: [(&str, &str, u32); 19] = [
    ("change.yml", "change", 10),
    ("ci.yml", "ci", 5),
    ("ci.yml", "host", 10),
    ("ci.yml", "intel", 30),
    ("ci.yml", "linux", 30),
    ("ci.yml", "platforms", 30),
    ("ci.yml", "power", 30),
    ("ci.yml", "storage", 30),
    ("ci.yml", "text", 10),
    ("ci.yml", "travel", 10),
    ("release.yml", "files", 20),
    ("release.yml", "linux", 30),
    ("release.yml", "publish", 15),
    ("release.yml", "ready", 10),
    ("release.yml", "sign", 10),
    ("release.yml", "signed", 15),
    ("release.yml", "systems", 45),
    ("weekly.yml", "libraries", 30),
    ("night.yml", "random", 75),
];

/// The jobs that only build the tools share what they keep, which is the same in all of them.
const TOOLS: [&str; 3] = ["change", "host", "text"];

/// Each job of this repository, with the file of its workflow and its name.
fn jobs() -> Vec<(String, String, Node)> {
    let pages = this_repository().pages().unwrap();
    let workflows = pages
        .iter()
        .filter_map(|page| Some((page.path.strip_prefix(FOLDER)?, &page.content)));
    let mut jobs = Vec::new();
    for (file, content) in workflows {
        let Node::Map(entries) = read(content).unwrap() else {
            panic!("{file}");
        };
        let of_workflow = entries.into_iter().find(|(key, _)| key == "jobs");
        let Some((_, Node::Map(of_workflow))) = of_workflow else {
            panic!("{file}");
        };
        jobs.extend(
            of_workflow
                .into_iter()
                .map(|(name, job)| (file.to_owned(), name, job)),
        );
    }
    jobs
}

#[test]
fn flu_1_7_no_job_has_a_wider_limit_of_time() {
    let mut limits: Vec<(String, String, u32)> = jobs()
        .into_iter()
        .map(|(file, name, job)| {
            let minutes = job.get("timeout-minutes").and_then(Node::text);
            (file, name, minutes.unwrap().parse().unwrap())
        })
        .collect();
    limits.sort();
    let mut expected =
        LIMITS.map(|(file, name, minutes)| (file.to_owned(), name.to_owned(), minutes));
    expected.sort();
    assert_eq!(limits, expected);
}

#[test]
fn flu_1_7_each_job_and_each_system_keeps_its_own_cache() {
    let mut owners: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (_, name, job) in jobs() {
        let keys = steps(&job)
            .iter()
            .filter(|step| {
                let uses = step.get("uses").and_then(Node::text);
                uses.is_some_and(|uses| uses.starts_with("actions/cache@"))
            })
            .map(|step| step.get("with").unwrap().get("key").unwrap());
        let of_systems = job.get("strategy").is_some();
        for key in keys {
            let key = key.text().unwrap().to_owned();
            assert!(!of_systems || key.contains("${{ matrix.system }}"), "{key}");
            owners.entry(key).or_default().push(name.clone());
        }
    }
    assert!(owners.len() > 3, "{owners:?}");
    for (key, mut names) in owners {
        names.sort();
        assert!(names.len() == 1 || names == TOOLS, "{key}: {names:?}");
    }
}

#[test]
fn flu_1_7_a_system_that_fails_does_not_hide_the_others() {
    let mut seen: usize = 0;
    for (file, name, job) in jobs() {
        if let Some(strategy) = job.get("strategy") {
            let stops = strategy.get("fail-fast").and_then(Node::text);
            assert_eq!(stops, Some("false"), "{file}, {name}");
            seen += 1;
        }
    }
    assert!(seen > 4, "{seen}");
}
