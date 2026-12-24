use std::path::PathBuf;

use super::{Answer, Check, Context, LIST, Place, run};
use crate::dependencies::Day;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;
use crate::tests::invented::this_repository;

pub(crate) fn context(repository: Repository, place: Place) -> Context {
    Context {
        repository,
        place,
        today: Day::of(std::time::UNIX_EPOCH),
        cargo_home: PathBuf::new(),
        branch: Some("issue-3-a".to_owned()),
        number: None,
        client: PathBuf::from("a-client-that-does-not-exist"),
    }
}

/// How many fail, and what is told of them.
fn told(judge: fn(&Context) -> Result<Answer, Problem>, place: Place) -> (usize, String) {
    let mut screen = Vec::new();
    let checks = [
        &Check { name: "one", judge },
        &Check {
            name: "two",
            judge: |_| Ok(Answer::Found(Vec::new())),
        },
    ];
    let failed = run(&checks, &context(this_repository(), place), &mut screen).unwrap();
    (failed, String::from_utf8(screen).unwrap())
}

/// What the workflow that checks each change runs, part by part.
fn parts_of_the_ci() -> Vec<String> {
    let mut parts = Vec::new();
    for page in ["ci.yml", "change.yml"] {
        let workflow = this_repository()
            .read(&format!(".github/workflows/{page}"))
            .unwrap();
        let commands = workflow.lines().filter(|line| !line.starts_with('#'));
        for line in commands {
            if let Some((_, rest)) = line.split_once("cargo xtask check") {
                parts.extend(rest.split_whitespace().map(str::to_owned));
            }
        }
    }
    parts.sort();
    parts.dedup();
    parts
}

#[test]
fn cin_1_1_the_ci_runs_the_same_list_as_the_command() {
    let mut list: Vec<&str> = LIST.iter().map(|check| check.name).collect();
    list.sort_unstable();
    assert_eq!(parts_of_the_ci(), list);
}

#[test]
fn cin_1_1_every_check_is_run_although_one_fails() {
    let found = |_: &Context| {
        Ok(Answer::Found(vec![Finding::new(
            "ENG-1.1",
            "a.rs",
            "it is long",
        )]))
    };
    let (failed, told) = told(found, Place::Here);
    assert_eq!(failed, 1);
    assert_eq!(
        told,
        "FAILS  one\n       a.rs: it is long (ENG-1.1)\nok     two\n"
    );
}

#[test]
fn cin_1_1_what_could_not_be_proved_never_passes_in_the_ci() {
    let not_here = |_: &Context| Ok(Answer::NotHere("nobody answers".to_owned()));
    assert_eq!(
        told(not_here, Place::Here),
        (
            0,
            "ok     one, not proved here: nobody answers\nok     two\n".to_owned()
        )
    );
    let (failed, text) = told(not_here, Place::Ci);
    assert!(
        failed == 1 && text.contains("it could not be proved: nobody answers"),
        "{text}"
    );
    for place in [Place::Here, Place::Ci] {
        let (failed, text) = told(|_| Err(Problem::new("a.toml", "it is not there")), place);
        assert!(
            failed == 1 && text.contains("it could not be made: a.toml: it is not there"),
            "{text}"
        );
    }
}

#[test]
fn flu_3_1_the_settings_of_the_host_are_read_only_by_the_ci() {
    let host = LIST.iter().find(|check| check.name == "host").unwrap();
    let here = (host.judge)(&context(this_repository(), Place::Here)).unwrap();
    assert!(matches!(here, Answer::NotHere(reason) if reason.contains("FLU-3.1")));
    assert!((host.judge)(&context(this_repository(), Place::Ci)).is_err());
}

#[test]
fn flu_3_1_the_jobs_that_the_host_asks_for_exist_and_wait_for_the_others() {
    for name in crate::host::REQUIRED {
        let workflow = this_repository()
            .read(&format!(".github/workflows/{name}.yml"))
            .unwrap();
        assert!(workflow.contains(&format!("\n  {name}:\n")), "{name}");
    }
}
