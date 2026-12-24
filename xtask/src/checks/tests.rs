use std::path::PathBuf;

use super::{Answer, Check, Context, LIST, Place, run};
use crate::dependencies::Day;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;
use crate::tests::invented::{Invented, this_repository};

pub(crate) fn context(repository: Repository, place: Place) -> Context {
    Context {
        repository,
        place,
        today: Day::of(std::time::UNIX_EPOCH),
        cargo_home: PathBuf::new(),
        branch: Some("issue-3-a".to_owned()),
        number: None,
        ask: |address| Err(Problem::new(address, "nobody answers")),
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

/// A copy of this repository, with these files changed.
fn copy(changed: &[(&str, &str)]) -> Invented {
    let this = this_repository();
    let pages = this.pages().unwrap();
    let files: Vec<(&str, &str)> = pages
        .iter()
        .map(|page| (page.path.as_str(), page.content.as_str()))
        .collect();
    let invented = Invented::new(&files);
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    invented.git(&["checkout", "--quiet", "-b", "issue-3-a"]);
    invented.write(changed);
    invented
}

fn judge(name: &str, context: &Context) -> Vec<String> {
    let check = LIST.iter().find(|check| check.name == name).unwrap();
    match (check.judge)(context).unwrap() {
        Answer::Found(findings) => findings.iter().map(Finding::to_string).collect(),
        Answer::NotHere(reason) => vec![reason],
    }
}

/// Each check has its own tests: this one sees that the command calls them all.
#[test]
fn cin_1_4_each_fault_of_the_files_is_told_with_its_reason() {
    let missing = format!("{}-9.9", "ENG");
    let spanish = ["Esto", "es", "una", "prueba", "que", "no", "pasa"].join(" ");
    let code = format!(
        "// {missing}\n// {spanish}\nstatic A: AtomicU8 = AtomicU8::new(0);\n#[allow(dead_code)]\npub fn a(b: bool) {{\n    _ = std::fs::read(\"ornis\");\n    VecDeque::new();\n{}}}\n",
        "\n".repeat(60)
    );
    let secret = format!("key = \"ghp_{}\"", "a1B2".repeat(12));
    let kernel = "[package]\nname = \"nucifraga-kernel\"\n[dependencies]\nreqwest = \"1\"\njiff = \"=1.1.1\"\nnucifraga = { path = \"../nucifraga\" }\n";
    let invented = copy(&[
        ("crates/nucifraga-kernel/Cargo.toml", kernel),
        ("crates/nucifraga-kernel/src/lib.rs", &code),
        (
            "crates/nucifraga-kernel/src/large.rs",
            &"struct A;\n".repeat(12_000),
        ),
        ("crates/nucifraga-kernel/en.json", "{\"a\": \"One\"}"),
        (
            "crates/nucifraga/Cargo.toml",
            "[package]\nname = \"nucifraga\"\n[lints]\nworkspace = true\n[dependencies]\njiff = \"=1.1.1\"\n",
        ),
        ("crates/nucifraga/src/lib.rs", ""),
        ("docs/page.md", &format!("[a](none.md)\n{secret}\n")),
        (
            ".github/workflows/bad.yml",
            "on: push\njobs:\n  a:\n    continue-on-error: true\n    steps:\n      - uses: a/b@v1\n",
        ),
        (".github/dependabot.yml", "version: 2\n"),
        (
            "Cargo.lock",
            "version = 4\n[[package]]\nname = \"a\"\nversion = \"1.0.0\"\nsource = \"git+https://example.com\"\n",
        ),
        (".github/CODEOWNERS", ""),
        ("contracts/schemas/nucifraga.error-1.schema.json", "{}"),
    ]);
    invented.git(&["tag", "v0.1.0"]);
    let told = judge(
        "repository",
        &context(invented.repository.clone(), Place::Here),
    );
    for words in [
        "ARC-2.1",
        "ARC-2.2",
        "ARC-2.5",
        "ARC-2.6",
        "ENG-1.1)",
        "ENG-1.3",
        "ENG-1.4",
        "ENG-1.6",
        "ENG-1.12",
        "ENG-2.2",
        "TEC-1.3",
        "TEC-4.1",
        "TEC-4.2",
        "TEC-4.4",
        "CIN-1.2",
        "TST-2.2",
        "FLU-1.7",
        "FLU-3.4",
        "not in English",
        "a secret",
        "which does not exist (CIN-1.4)",
        "is not in crates/nucifraga-kernel/es.json",
        "it does not take the lints",
        "it silences a check",
        "(ARC-2.3)",
        "(TEC-4.5)",
        "(ENG-3.1)",
    ] {
        assert!(
            told.iter().any(|one| one.contains(words)),
            "{words} is not told: {told:#?}"
        );
    }
}

#[test]
fn cin_1_4_each_fault_of_a_change_is_told_with_its_reason() {
    let invented = copy(&[
        ("AGENTS.md", "Other"),
        ("docs/page.md", "One"),
        ("crates/nucifraga-store/src/lib.rs", ""),
    ]);
    invented.commit("one thing");
    let mut context = context(invented.repository.clone(), Place::Ci);
    context.number = Some(11);
    context.ask = |address| {
        assert!(
            address.ends_with("/issues/3") || address.ends_with("/pulls/11"),
            "{address}"
        );
        Ok("{\"body\": \"## Rules\\r\\n\\r\\nENG-1.1, STO-1.2\\r\\n\\r\\n## Files\\r\\n- `docs/`\"}".to_owned())
    };
    let told = judge("change", &context);
    for words in [
        "Conventional Commits",
        "its issue, #3",
        "AGENTS.md: it is of the specification",
        "crates/nucifraga-store/src/lib.rs: it is not in \"Files\" of #3",
        "STO-1.2: no test",
        "(FLU-1.3)",
    ] {
        assert!(
            told.iter().any(|one| one.contains(words)),
            "{words} is not told: {told:#?}"
        );
    }
    assert!(
        !told
            .iter()
            .any(|one| one.contains("ENG-1.1: ") || one.contains("docs/page.md")),
        "{told:#?}"
    );
    context.branch = Some("feature/x".to_owned());
    assert!(judge("change", &context)[0].starts_with("feature/x: "));
}

#[test]
fn cin_1_4_what_the_host_does_not_answer_is_said_and_never_passes_in_the_ci() {
    let invented = copy(&[]);
    let told = judge("change", &context(invented.repository.clone(), Place::Here));
    assert!(
        told.len() == 1 && told[0].contains("its issue") && told[0].contains("the reviews"),
        "{told:?}"
    );
    let change = LIST.iter().find(|check| check.name == "change").unwrap();
    assert!((change.judge)(&context(invented.repository.clone(), Place::Ci)).is_err());
}

#[test]
fn cin_1_1_what_the_specification_generates_goes_in_the_change() {
    let invented = Invented::new(&[
        ("tools/all.py", "open('list.md', 'w').write('new')\n"),
        ("list.md", "old"),
    ]);
    let context = context(invented.repository.clone(), Place::Here);
    let told = judge("specification", &context);
    assert!(
        told.len() == 1 && told[0].contains("it wrote again"),
        "{told:?}"
    );
    invented.commit("docs: write it");
    assert!(judge("specification", &context).is_empty());
    invented.write(&[("tools/all.py", "raise SystemExit('a rule fails')\n")]);
    assert!(judge("specification", &context)[0].contains("a rule fails"));
}
