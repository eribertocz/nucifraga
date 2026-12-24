use super::{Ended, run};
use crate::checks::Place;
use crate::checks::tests::context;
use crate::problem::Problem;
use crate::tests::invented::{Invented, this_repository};

/// How a command ends in this repository, and what it writes.
fn call(words: &[&str], context: &crate::checks::Context) -> (Result<Ended, Problem>, String) {
    let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
    let mut screen = Vec::new();
    let ended = run(&words, context, &mut screen);
    (ended, String::from_utf8(screen).unwrap())
}

#[test]
fn cin_1_1_a_command_or_a_part_that_does_not_exist_is_refused() {
    let here = context(this_repository(), Place::Here);
    for words in [
        &["chek"][..],
        &["check", "test"],
        &["tag"],
        &["check", "host", "nothing"],
    ] {
        let (ended, told) = call(words, &here);
        assert!(ended.is_err() && told.is_empty(), "{words:?}");
    }
    let reason = call(&["check", "test"], &here).0.unwrap_err().to_string();
    assert!(
        reason.starts_with("test: ") && reason.contains("tests, measures"),
        "{reason}"
    );
    assert!(call(&[], &here).1.contains("cargo xtask check"));
}

#[test]
fn cin_1_1_a_part_runs_by_itself_and_its_answer_is_that_of_the_command() {
    let (ended, told) = call(&["check", "host"], &context(this_repository(), Place::Here));
    assert_eq!(ended.unwrap(), Ended::Well);
    assert!(
        told.starts_with("ok     host\n       not proved here"),
        "{told}"
    );
    let (ended, told) = call(&["check", "host"], &context(this_repository(), Place::Ci));
    assert_eq!(ended.unwrap(), Ended::Badly);
    assert!(told.starts_with("FAILS  host"), "{told}");
}

#[test]
fn flu_1_5_the_command_that_publishes_asks_about_its_tag() {
    let here = context(this_repository(), Place::Here);
    assert_eq!(call(&["tag", "v0.1.0"], &here).0.unwrap(), Ended::Well);
    let (ended, told) = call(&["tag", "0.1"], &here);
    assert_eq!(ended.unwrap(), Ended::Badly);
    assert!(told.contains("FLU-1.5"));
}

#[test]
fn flu_1_7_the_ci_asks_whether_there_is_something_to_build() {
    let invented = Invented::new(&[("README.md", "")]);
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let root = invented.repository.root().to_owned();
    let builds = |branch: Option<&str>| {
        let mut context = context(crate::repository::Repository::new(&root), Place::Ci);
        context.branch = branch.map(str::to_owned);
        call(&["builds"], &context).1
    };
    invented.write(&[("README.md", "Other")]);
    assert_eq!(builds(Some("spec/a")), "builds=false\n");
    assert_eq!(builds(None), "builds=true\n");
    invented.write(&[("Cargo.toml", "")]);
    assert_eq!(builds(Some("spec/a")), "builds=true\n");
}
