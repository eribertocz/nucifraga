use std::path::PathBuf;

use super::{Answer, Check, Context, LIST, Place, run};
use crate::dependencies::Day;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;
use crate::tests::invented::{Invented, this_repository};
use crate::tests::whole::{ENGLISH, MANIFEST, ORDER, OVERVIEW, SPANISH, TECHNOLOGY, TEXTS, whole};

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
            "ok     one\n       not proved here: nobody answers\nok     two\n".to_owned()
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

/// The smallest whole repository, in the branch of an issue, with these files changed.
fn copy(changed: &[(&str, &str)]) -> Invented {
    let invented = Invented::new(&whole());
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    invented.git(&["checkout", "--quiet", "-b", "issue-3-a"]);
    invented.write(changed);
    invented
}

#[test]
fn cin_1_4_a_whole_repository_has_no_fault() {
    let invented = copy(&[]);
    assert_eq!(
        judge(
            "repository",
            &context(invented.repository.clone(), Place::Ci)
        ),
        [""; 0]
    );
}

fn judge(name: &str, context: &Context) -> Vec<String> {
    let check = LIST.iter().find(|check| check.name == name).unwrap();
    match (check.judge)(context).unwrap() {
        Answer::Found(findings) | Answer::Told(findings) => {
            findings.iter().map(Finding::to_string).collect()
        }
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
    let technology = TECHNOLOGY
        .1
        .replace("| jiff | 1", "| object_store | 1.0.0 | a | b |\n| jiff | 1");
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
        ("docs/a b.md", ""),
        ("crates/helper/a.txt", ""),
        (TECHNOLOGY.0, &technology),
        (
            "crates/nucifraga-memory/Cargo.toml",
            "[package]\nname = \"nucifraga-map\"\n",
        ),
        ("crates/nucifraga-memory/src/lib.rs", ""),
        ("rustfmt.toml", ""),
        ("contracts/schemas/a-1.schema.json", "{}"),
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
        "is not an exact version",
        "it does not come from crates.io",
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
        "is not a copy of xtask/src/architecture/pure.clippy.toml",
        "reaches outside",
        "so nobody builds it",
        "a name of a file has only",
        "the format is that of the tool",
        "TEC-2.2",
        "its only place",
        "a folder of crates/ has the name",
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

#[test]
fn flu_1_1_a_change_is_not_its_own_issue() {
    let invented = copy(&[("docs/page.md", "One")]);
    let mut context = context(invented.repository.clone(), Place::Ci);
    context.ask = |_| Ok("{\"body\": \"## Files\\n- `docs/`\", \"pull_request\": {}}".to_owned());
    let change = LIST.iter().find(|check| check.name == "change").unwrap();
    let problem = (change.judge)(&context).unwrap_err().to_string();
    assert!(
        problem.contains("issues/3") && problem.contains("not its own issue"),
        "{problem}"
    );
}

#[test]
fn cin_1_4_a_secret_in_the_history_of_a_change_is_told() {
    let secret = format!("ghp_{}", "a1B2".repeat(12));
    let invented = copy(&[("docs/page.md", &secret)]);
    invented.commit("docs: add (#3)");
    std::fs::remove_file(invented.repository.root().join("docs/page.md")).unwrap();
    invented.commit("docs: take away (#3)");
    let mut context = context(invented.repository.clone(), Place::Ci);
    context.ask = |_| Ok("{\"body\": \"\"}".to_owned());
    assert!(
        judge("change", &context)
            .iter()
            .any(|one| one.starts_with("commit ") && one.contains("a secret"))
    );
}

/// A repository with one crate, that builds and passes, and whatever is changed in it.
fn small(changed: &[(&str, &str)]) -> Invented {
    small_of("nucifraga-libraries", changed)
}

/// The same, with a crate of this name.
fn small_of(name: &str, changed: &[(&str, &str)]) -> Invented {
    let order = this_repository().read("architecture/order.toml").unwrap();
    let invented = Invented::new(&[
        (
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"xtask/*\"]\n[workspace.dependencies]\nabcd = \"=1.0.0\"\n",
        ),
        (
            "Cargo.lock",
            &format!("version = 4\n\n[[package]]\nname = \"{name}\"\nversion = \"0.0.0\"\n"),
        ),
        (
            "xtask/nucifraga-libraries/Cargo.toml",
            &format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n"),
        ),
        (CODE, GOOD),
        (".gitignore", "target\n"),
        (".github/specification-scope.txt", "spec/\n"),
        ("architecture/order.toml", &order),
        ("NOTICES", ""),
    ]);
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    invented.git(&["checkout", "--quiet", "-b", "issue-3-a"]);
    invented.write(changed);
    invented
}

const CODE: &str = "xtask/nucifraga-libraries/src/lib.rs";
const GOOD: &str = "//! One.\n\n/// Two.\npub fn two() -> u8 {\n    2\n}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn a() {\n        assert_eq!(super::two(), 2);\n    }\n}\n";

/// The same call that the command makes, over a repository where only that part finds something.
#[test]
fn cin_1_1_each_part_that_builds_is_seen_to_fail_by_its_own_call() {
    for (part, code, words) in [
        ("lints", "//! One.\nfn  one( ) {}\n", "cargo fmt"),
        ("lints", "//! One.\n\nfn one() {}\n", "cargo clippy"),
        ("libraries", "//! One.\n\nuse other as _;\n", "(TEC-2.1)"),
        (
            "tests",
            "//! One.\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn a() {\n        panic!();\n    }\n}\n",
            "(TST-1.1)",
        ),
    ] {
        let good = small(&[]);
        let here = |invented: &Invented| context(invented.repository.clone(), Place::Here);
        assert_eq!(judge(part, &here(&good)), [""; 0], "{part}");
        let told = judge(part, &here(&small(&[(CODE, code)])));
        assert!(
            told.len() == 1 && told[0].contains(words),
            "{part}: {told:?}"
        );
    }
}

/// The tests of the storage go faster, and nothing else changes: neither what they check, nor what is delivered.
#[test]
fn cin_1_6_only_the_crates_of_the_storage_are_optimized_for_their_tests() {
    let manifest: toml::Table = this_repository().read_toml("Cargo.toml").unwrap();
    let expected = toml::toml! {
        [dev.package]
        nucifraga-contracts = { opt-level = 1 }
        nucifraga-ports = { opt-level = 1 }
        nucifraga-store = { opt-level = 1 }
    };
    assert_eq!(manifest["profile"].as_table(), Some(&expected));
}

/// The tests of the storage are a part, and those of the other crates are another one (CIN-1.6).
#[test]
fn cin_1_6_each_part_of_the_tests_sees_only_what_fails_in_its_crates() {
    let fails = GOOD.replace("two(), 2", "two(), 3");
    for (name, part, other) in [
        ("nucifraga-store", "storage", "tests"),
        ("nucifraga-libraries", "tests", "storage"),
    ] {
        let judge = |part: &str, code: &str| {
            let invented = small_of(name, &[(CODE, code)]);
            judge(part, &context(invented.repository.clone(), Place::Here))
        };
        assert_eq!(judge(part, GOOD), [""; 0], "{name}");
        let told = judge(part, &fails);
        assert!(
            told.len() == 1 && told[0].contains("tests::a"),
            "{name}: {told:?}"
        );
        let told = judge(other, &fails);
        assert!(
            told.iter().all(|one| !one.contains("tests::a")),
            "{name}: {told:?}"
        );
    }
}

#[test]
fn arc_2_2_the_part_of_the_lints_asks_more_of_a_pure_crate_but_not_of_its_tests() {
    let folder = "xtask/nucifraga-libraries";
    let read = "std::fs::read(\"a\").is_ok()";
    let test = format!(
        "//! One.\n\n#[cfg(test)]\nmod tests {{\n    #[test]\n    fn a() {{\n        assert!(!{read});\n    }}\n}}\n"
    );
    let list = (format!("{folder}/clippy.toml"), crate::architecture::PURE);
    let judge = |code: &str| {
        let invented = small(&[(CODE, code), (&list.0, list.1)]);
        judge("lints", &context(invented.repository.clone(), Place::Here))
    };
    assert_eq!(judge(&test), [""; 0]);
    let product = format!("//! One.\n\n/// Two.\npub fn a() -> bool {{\n    {read}\n}}\n");
    let told = judge(&product);
    assert!(
        told.len() == 1 && told[0].contains("disallowed"),
        "{told:?}"
    );
}

#[test]
fn prf_1_4_the_part_of_the_measures_is_seen_to_fail_by_its_own_call() {
    let bench = |number: u8| {
        format!("fn main() {{\n    println!(\"measure: read {number} instructions\");\n}}\n")
    };
    let place = "xtask/nucifraga-libraries/benches/speed.rs";
    let manifest = "[package]\nname = \"nucifraga-libraries\"\nedition = \"2024\"\n[[bench]]\nname = \"speed\"\nharness = false\n";
    let invented = small(&[
        ("xtask/nucifraga-libraries/Cargo.toml", manifest),
        (place, &bench(100)),
    ]);
    invented.commit("feat: one (#3)");
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    invented.write(&[(place, &bench(200))]);
    invented.commit("feat: two (#3)");
    let told = judge(
        "measures",
        &context(invented.repository.clone(), Place::Here),
    );
    assert!(told.len() == 1 && told[0].contains("(PRF-1.4)"), "{told:?}");
}

/// Cargo reads no index for a repository without libraries, so an invented one is enough and nothing needs the network.
fn with_index(invented: &Invented) -> Context {
    let home = invented.repository.root().join("target/home");
    let folder = "target/home/registry/index/index.crates.io-0/.cache/ab/cd/abcd";
    invented.write(&[(
        folder,
        "\0{\"vers\":\"1.0.0\",\"pubtime\":\"2026-01-10T00:00:00Z\"}\0",
    )]);
    let mut context = context(invented.repository.clone(), Place::Here);
    context.cargo_home = home;
    context
}

/// A day of 2026, or of two years later.
fn day(days: u64) -> Day {
    Day::of(
        std::time::UNIX_EPOCH
            .checked_add(std::time::Duration::from_secs(
                86_400_u64.saturating_mul(days),
            ))
            .unwrap(),
    )
}
const IN_2026: u64 = 20_600;
const IN_2028: u64 = 21_300;

#[test]
fn tec_4_2_the_part_of_the_versions_is_seen_to_fail_by_its_own_call() {
    let invented = small(&[]);
    let mut context = with_index(&invented);
    context.today = day(IN_2026);
    assert!(judge("versions", &context)[0].starts_with("NOTICES: "));
    crate::dependencies::write_notices(&invented.repository).unwrap();
    assert_eq!(judge("versions", &context), [""; 0]);
    let fix = "[[workspace.metadata.security-fix]]\nlibrary = \"abcd\"\nversion = \"1.0.0\"\nnotice = \"\"\n";
    let manifest = format!("{}{fix}", invented.repository.read("Cargo.toml").unwrap());
    invented.write(&[("Cargo.toml", &manifest)]);
    let told = judge("versions", &context);
    assert!(
        told.len() == 1 && told[0].contains("without its notice"),
        "{told:?}"
    );
}

#[test]
fn tec_4_5_what_is_looked_at_each_week_is_seen_to_fail_by_its_own_call() {
    let invented = small(&[("deny.toml", "nothing that it understands")]);
    let mut context = with_index(&invented);
    let mut told = |days: u64| {
        context.today = day(days);
        let mut screen = Vec::new();
        let [_, abandoned, advisories] = &super::WATCH;
        let failed = run(&[abandoned, advisories], &context, &mut screen).unwrap();
        (failed, String::from_utf8(screen).unwrap())
    };
    let (failed, text) = told(IN_2028);
    assert!(
        failed == 2 && text.contains("abcd: its last version is") && text.contains("(TEC-4.5)"),
        "{text}"
    );
    // `cargo deny` is not everywhere: it is called, and what it cannot do never passes.
    assert!(
        text.contains("FAILS  advisories\n       it could not be made: cargo deny: "),
        "{text}"
    );
    let (failed, text) = told(IN_2026);
    assert!(failed == 1 && text.contains("ok     abandoned"), "{text}");
    assert!(LIST.iter().any(|check| check.name == "advisories"));
}

/// `cargo deny` is another program here, that finds one thing: so nothing needs the network, nor the real one.
#[test]
fn tec_4_5_what_cargo_deny_finds_comes_out_of_its_part() {
    let line = r#"{"type":"diagnostic","fields":{"severity":"error","code":"unmaintained","message":"nobody answers","graphs":[{"Krate":{"name":"abcd","version":"1.0.0"}}]}}"#;
    let version = crate::dependencies::VERSION;
    let program = format!(
        "fn main() {{\n    if std::env::args().any(|one| one == \"--version\") {{\n        println!(\"cargo-deny {version}\");\n        return;\n    }}\n    eprintln!(\"{{}}\", {line:?});\n    std::process::exit(1);\n}}\n"
    );
    let invented = small(&[
        (
            ".cargo/config.toml",
            "[alias]\ndeny = \"run --quiet --package deny --\"\n",
        ),
        (
            "xtask/deny/Cargo.toml",
            "[package]\nname = \"deny\"\nedition = \"2024\"\n",
        ),
        ("xtask/deny/src/main.rs", &program),
    ]);
    let context = context(invented.repository.clone(), Place::Ci);
    assert_eq!(
        judge("advisories", &context),
        ["abcd 1.0.0: unmaintained: nobody answers (TEC-4.5)"]
    );
}

/// Whether `repository` passes, and what it tells, after a change of the main branch and another of this branch.
fn judged(
    branch: Option<&str>,
    in_main: &[(&str, &str)],
    in_branch: &[(&str, &str)],
) -> (bool, Vec<String>) {
    let invented = copy(&[]);
    invented.git(&["checkout", "--quiet", "main"]);
    invented.write(in_main);
    invented.commit("docs: change the main branch");
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    invented.write(in_branch);
    let mut context = context(invented.repository.clone(), Place::Ci);
    context.branch = branch.map(str::to_owned);
    let check = LIST
        .iter()
        .find(|check| check.name == "repository")
        .unwrap();
    let mut screen = Vec::new();
    let failed = run(&[check], &context, &mut screen).unwrap();
    let told = String::from_utf8(screen).unwrap();
    (
        failed == 0,
        told.lines().skip(1).map(str::to_owned).collect(),
    )
}

/// For something that both sides say: a change of the table alone, one of the code alone, and its name.
fn assert_goes_first(table: (&str, &str), code: (&str, &str), name: &str) {
    let assert_told = |(passes, told): (bool, Vec<String>), expected: bool| {
        assert!(
            passes == expected && told.iter().any(|one| one.contains(name)),
            "{expected}: {told:#?}"
        );
    };
    // The table alone, in its branch, and then in the main one: it passes, and tells what is to be brought.
    assert_told(judged(Some("spec/a"), &[], &[table]), true);
    assert_told(judged(None, &[table], &[]), true);
    // A change of the code that does not touch it, and one that gives it another value.
    assert_told(
        judged(Some("issue-3-a"), &[table], &[("docs/a.md", "One")]),
        true,
    );
    assert_told(judged(Some("issue-3-a"), &[table], &[code]), false);
}

/// A text with one thing changed.
fn changed(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from}");
    text.replacen(from, to, 1)
}

#[test]
fn flu_1_2_a_version_changes_first_in_the_specification() {
    let table = changed(TECHNOLOGY.1, "| zeroize | 1.9.2 |", "| zeroize | 1.9.3 |");
    let code = changed(MANIFEST.1, "=1.9.2", "=1.9.1");
    assert_goes_first((TECHNOLOGY.0, &table), (MANIFEST.0, &code), "zeroize");
}

#[test]
fn flu_1_2_a_crate_changes_first_in_the_specification() {
    let table = changed(
        OVERVIEW.1,
        "| 7 | `nucifraga-engine` |",
        "| 6 | `nucifraga-engine` |",
    );
    let code = changed(ORDER.1, "crates = [\"nucifraga-engine\"]", "crates = []");
    assert_goes_first((OVERVIEW.0, &table), (ORDER.0, &code), "nucifraga-engine");
}

const CHECK_OK: &str = "| `check.ok` | Four. | Cuatro. |";

/// The texts of the specification with one more, `check.new`.
fn with_a_new_text() -> String {
    let more = format!("{CHECK_OK}\n| `check.new` | Six. | Seis. |");
    changed(TEXTS.1, CHECK_OK, &more)
}

#[test]
fn flu_3_3_a_text_changes_first_in_the_specification() {
    let other = changed(TEXTS.1, CHECK_OK, "| `check.ok` | Six. | Cuatro. |");
    // Either of the two catalogs, alone.
    for (path, text) in [ENGLISH, SPANISH] {
        let touched = format!("# One.\n{text}");
        assert_goes_first((TEXTS.0, &other), (path, &touched), "`check.ok`");
    }
}

/// While a version is being built, its texts arrive in several changes, and each one touches the catalogs.
#[test]
fn txt_1_4_a_change_of_the_catalogs_may_leave_texts_for_another_one() {
    let table = with_a_new_text();
    for (path, text) in [ENGLISH, SPANISH] {
        let touched = format!("# One.\n{text}");
        let (passes, told) = judged(Some("issue-3-a"), &[(TEXTS.0, &table)], &[(path, &touched)]);
        assert!(
            passes && told.iter().any(|one| one.contains("`check.new`")),
            "{told:#?}"
        );
    }
}

#[test]
fn flu_3_3_the_change_that_brings_a_text_passes() {
    let brought = judged(
        Some("issue-3-a"),
        &[(TEXTS.0, &with_a_new_text())],
        &[
            (
                ENGLISH.0,
                &changed(ENGLISH.1, "ok =", "new = \"Six.\"\nok ="),
            ),
            (
                SPANISH.0,
                &changed(SPANISH.1, "ok =", "new = \"Seis.\"\nok ="),
            ),
        ],
    );
    assert_eq!(brought, (true, Vec::new()));
}

/// A catalog with one more text, `check.new`.
fn with_one_more((path, text): (&'static str, &str)) -> (&'static str, String) {
    (path, changed(text, "ok =", "new = \"6\"\nok ="))
}

/// The specification takes it away first, and the catalogs later. Nobody adds one that it does not have.
#[test]
fn flu_3_3_a_text_is_taken_away_first_in_the_specification() {
    let (english, spanish) = (with_one_more(ENGLISH), with_one_more(SPANISH));
    let both = [(english.0, english.1.as_str()), (spanish.0, &spanish.1)];
    let is_told = |(passes, told): (bool, Vec<String>), expected: bool| {
        let named = told
            .iter()
            .filter(|one| one.contains("`check.new`, and spec/") && one.contains("(TXT-1.4)"));
        assert!(passes == expected && named.count() == 2, "{told:#?}");
    };
    for branch in [None, Some("spec/a"), Some("issue-3-a")] {
        is_told(judged(branch, &both, &[]), true);
    }
    is_told(judged(Some("issue-3-a"), &[], &both), false);
    let taken_away = judged(Some("issue-3-a"), &both, &[ENGLISH, SPANISH]);
    assert_eq!(taken_away, (true, Vec::new()));
}

/// Nobody has to bring it from the specification, so it never waits, whoever makes the change.
#[test]
fn txt_1_4_a_text_that_a_language_lacks_fails_always() {
    let english = with_one_more(ENGLISH);
    for table in [TEXTS.1.to_owned(), with_a_new_text()] {
        let in_main = [(TEXTS.0, table.as_str()), (english.0, &english.1)];
        for branch in [None, Some("spec/a"), Some("issue-3-a")] {
            let (passes, told) = judged(branch, &in_main, &[]);
            assert!(
                !passes
                    && told
                        .iter()
                        .any(|one| one.contains("`check.new` is not in crates/")),
                "{branch:?}: {told:#?}"
            );
        }
    }
}

/// What the table says, brought by the code, leaves nothing to tell.
#[test]
fn flu_1_2_the_change_that_brings_it_passes() {
    let table = changed(TECHNOLOGY.1, "| zeroize | 1.9.2 |", "| zeroize | 1.9.3 |");
    let code = changed(MANIFEST.1, "=1.9.2", "=1.9.3");
    let brought = judged(
        Some("issue-3-a"),
        &[(TECHNOLOGY.0, &table)],
        &[(MANIFEST.0, &code)],
    );
    assert_eq!(brought, (true, Vec::new()));
}

#[test]
fn flu_1_2_a_difference_is_looked_at_each_week() {
    let table = changed(TECHNOLOGY.1, "| zeroize | 1.9.2 |", "| zeroize | 1.9.3 |");
    let differences = |changed: &[(&str, &str)]| {
        let invented = copy(changed);
        let [differences, ..] = &super::WATCH;
        let mut screen = Vec::new();
        let failed = run(
            &[differences],
            &context(invented.repository.clone(), Place::Ci),
            &mut screen,
        )
        .unwrap();
        (failed, String::from_utf8(screen).unwrap())
    };
    assert_eq!(differences(&[]).0, 0);
    let (failed, told) = differences(&[(TECHNOLOGY.0, &table)]);
    assert!(
        failed == 1 && told.contains("zeroize: it asks for 1.9.2"),
        "{told}"
    );
    let (failed, told) = differences(&[(TEXTS.0, &with_a_new_text())]);
    assert!(failed == 1 && told.contains("`check.new`"), "{told}");
}
