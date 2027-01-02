use std::path::Path;

use super::{Part, check_suite, coverage, output, suite};
use crate::architecture::Order;
use crate::process;
use crate::repository::Repository;
use crate::source::sources;
use crate::tests::invented::{Invented, assert_one, page, source, this_repository, told};

fn order() -> Order {
    Order::read(&this_repository()).unwrap()
}

/// The findings of the suite of a repository with one crate of the kernel, this code and this feature.
fn check(code: &str) -> Vec<String> {
    let manifest =
        "[package]\nname = \"nucifraga-kernel\"\nedition = \"2024\"\n[features]\nextra = []\n";
    let invented = Invented::new(&[
        (
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
        ),
        (
            "Cargo.lock",
            "version = 4\n\n[[package]]\nname = \"nucifraga-kernel\"\nversion = \"0.0.0\"\n",
        ),
        ("crates/nucifraga-kernel/Cargo.toml", manifest),
        ("crates/nucifraga-kernel/src/lib.rs", code),
    ]);
    let sources = sources(&invented.repository.pages().unwrap(), &[]);
    told(&check_suite(&invented.repository, &order(), sources, Part::Others).unwrap())
}

const HALF: &str = "pub fn sign(number: i8) -> &'static str {\n    if number < 0 {\n        \"minus\"\n    } else {\n        \"plus\"\n    }\n}\n";

fn with_test(test: &str) -> String {
    format!(
        "{HALF}#[cfg(test)]\nmod tests {{\n    #[test]\n    fn one() {{\n        {test}\n    }}\n}}\n"
    )
}

/// A workspace with these crates, each one with this code.
fn workspace(crates: &[(&str, &str)]) -> Invented {
    let mut lock = "version = 4\n".to_owned();
    let mut files = vec![(
        "Cargo.toml".to_owned(),
        "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n".to_owned(),
    )];
    for (name, code) in crates {
        lock.push_str(&format!(
            "\n[[package]]\nname = \"{name}\"\nversion = \"0.0.0\"\n"
        ));
        let manifest = format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n");
        files.push((format!("crates/{name}/Cargo.toml"), manifest));
        files.push((format!("crates/{name}/src/lib.rs"), (*code).to_owned()));
    }
    files.push(("Cargo.lock".to_owned(), lock));
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, content)| (path.as_str(), content.as_str()))
        .collect();
    Invented::new(&files)
}

/// The two parts, one after the other, and the whole, each one in its order.
fn parts_and_whole(of: impl Fn(&[&str]) -> Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut parts = of(Part::Storage.packages());
    parts.extend(of(Part::Others.packages()));
    parts.sort();
    let mut whole = of(&["--workspace"]);
    whole.sort();
    (parts, whole)
}

#[test]
fn cin_1_6_the_two_parts_run_every_test_and_none_twice() {
    let code = |name: &str| format!("#[test]\nfn of_{name}() {{}}\n");
    let (store, kernel, new) = (code("store"), code("kernel"), code("new"));
    let invented = workspace(&[
        ("nucifraga-kernel", &kernel),
        ("nucifraga-new", &new),
        ("nucifraga-store", &store),
    ]);
    let (parts, whole) = parts_and_whole(|packages| {
        let mut cargo = process::cargo(invented.repository.root());
        let output = process::read(suite(&mut cargo, packages)).unwrap();
        let ran = output.lines().filter(|line| line.starts_with("test of_"));
        ran.map(str::to_owned).collect()
    });
    assert_eq!(whole.len(), 3, "{whole:?}");
    assert_eq!(parts, whole);
}

#[test]
fn cin_1_6_each_crate_of_this_repository_is_in_one_part() {
    let this: Repository = this_repository();
    let (parts, whole) = parts_and_whole(|packages| {
        let mut cargo = process::cargo(this.root());
        cargo.args(["tree", "--locked", "--depth", "0", "--prefix", "none"]);
        let output = process::read(cargo.args(packages)).unwrap();
        let named = output.lines().filter(|line| !line.is_empty());
        named.map(str::to_owned).collect()
    });
    assert!(whole.len() > 5, "{whole:?}");
    assert_eq!(parts, whole);
}

/// The program brings the code of the storage: what its tests do not run of it is not asked of them, but of the storage.
#[test]
fn tst_2_1_each_part_answers_for_the_coverage_of_its_crates() {
    let half = with_test("assert_eq!(super::sign(1), \"plus\");");
    let uses = "#[test]\nfn one() {\n    assert_eq!(nucifraga_store::sign(1), \"plus\");\n}\n";
    let invented = workspace(&[("nucifraga-kernel", uses), ("nucifraga-store", &half)]);
    let read = |path: &str| invented.repository.read(path).unwrap();
    let manifest = "crates/nucifraga-kernel/Cargo.toml";
    let needs = "[dependencies]\nnucifraga-store = { path = \"../nucifraga-store\" }\n";
    let lock = read("Cargo.lock").replacen(
        "\"0.0.0\"\n",
        "\"0.0.0\"\ndependencies = [\"nucifraga-store\"]\n",
        1,
    );
    invented.write(&[
        (manifest, &format!("{}{needs}", read(manifest))),
        ("Cargo.lock", &lock),
    ]);
    let found = |part| {
        let sources = sources(&invented.repository.pages().unwrap(), &[]);
        check_suite(&invented.repository, &order(), sources, part).unwrap()
    };
    assert_eq!(told(&found(Part::Others)), [""; 0]);
    assert_one(&found(Part::Storage), &["TST-2.1", "nucifraga-store: "]);
}

#[test]
fn tst_1_1_a_failing_test_stops_the_change() {
    let found = check(&with_test("assert_eq!(super::sign(1), \"minus\");"));
    assert_eq!(found.len(), 1);
    assert!(
        found[0].contains("(TST-1.1)") && found[0].contains("tests::one"),
        "{found:?}"
    );
}

/// Only the second run counts what is run, so only there this variable exists.
#[test]
fn tst_1_1_a_test_that_fails_only_in_the_second_run_stops_the_change() {
    let found = check(&with_test(
        "assert!(std::env::var_os(\"LLVM_PROFILE_FILE\").is_none());",
    ));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("(TST-1.1)") && found[0].contains("tests::one"),
        "{found:?}"
    );
}

#[test]
fn tst_1_1_a_failing_test_of_a_feature_stops_the_change() {
    let found = check(
        "#[cfg(feature = \"extra\")]\nmod more {\n    #[test]\n    fn one() {\n        panic!();\n    }\n}\n",
    );
    assert!(
        found.len() == 1 && found[0].contains("more::one"),
        "{found:?}"
    );
}

#[test]
fn tst_2_1_less_coverage_than_the_rule_is_refused() {
    let found = check(&with_test("assert_eq!(super::sign(1), \"plus\");"));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("nucifraga-kernel: ")
            && found[0].contains("95 %")
            && found[0].contains("(TST-2.1)"),
        "{found:?}"
    );
    let whole = "assert_eq!((super::sign(1), super::sign(-1)), (\"plus\", \"minus\"));";
    assert_eq!(check(&with_test(whole)), [""; 0]);
}

#[test]
fn eng_1_11_a_map_without_order_that_comes_out_is_refused() {
    let found = check(
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn one() {\n        let map: std::collections::HashSet<u8> = (0..99).collect();\n        println!(\"{map:?}\");\n    }\n}\n",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("tests::one: ") && found[0].contains("(ENG-1.11)"));
}

#[test]
fn eng_1_5_two_runs_say_the_same_but_for_the_clock_of_the_suite() {
    let run = |order: [&str; 2], time: &str, said: &str| {
        format!(
            "running 2 tests\ntest {} ... ok\ntest {} ... ok\n\nsuccesses:\n\n---- a stdout ----\n{said}\n\n\nsuccesses:\n    a\n    b\n\ntest result: ok. 2 passed; finished in {time}s\n",
            order[0], order[1]
        )
    };
    let first = run(["a", "b"], "0.01", "one\ntwo");
    assert!(output::compare(&first, &run(["b", "a"], "0.02", "one\ntwo")).is_empty());
    assert_one(
        &output::compare(&first, &run(["a", "b"], "0.01", "two\none")),
        &["a: ", "ENG-1.11"],
    );
    assert_one(
        &output::compare(&first, &first.replace("test b ... ok\n", "")),
        &["b: "],
    );
}

/// What `llvm-cov` says of a file with 100 regions, of which these were run.
fn export(path: &str, run: usize) -> String {
    export_of_copies(path, &[run])
}

/// The same, when several programs bring a copy of its only function and each one ran these.
fn export_of_copies(path: &str, runs: &[usize]) -> String {
    let copy = |run: &usize| {
        let regions: Vec<String> = (1..=100)
            .map(|line| format!("[{line},1,{line},9,{},0,0,0]", usize::from(line <= *run)))
            .collect();
        format!(
            "{{\"filenames\":[\"/root/{path}\"],\"regions\":[{}]}}",
            regions.join(",")
        )
    };
    let copies: Vec<String> = runs.iter().map(copy).collect();
    format!("{{\"data\":[{{\"functions\":[{}]}}]}}", copies.join(","))
}

#[test]
fn tst_2_1_a_region_run_by_only_one_of_two_copies_counts_as_run() {
    let path = "crates/nucifraga-kernel/src/lib.rs";
    let sources = [source(path, "struct A;")];
    let check = |runs: &[usize]| {
        let export = export_of_copies(path, runs);
        coverage::check(&export, Path::new("/root"), &order(), &sources).unwrap()
    };
    for runs in [[100, 0], [0, 100]] {
        assert!(check(&runs).is_empty(), "{runs:?}");
    }
    assert_one(&check(&[0, 0]), &["TST-2.1", "run 0 of its 100 regions"]);
}

#[test]
fn tst_2_1_each_layer_has_its_minimum() {
    let marked = "crates/nucifraga-store/src/keys.rs";
    let text = this_repository().read("architecture/order.toml").unwrap();
    let mut order: toml::Table = text.parse().unwrap();
    // An invented list, whatever the real one has.
    order["marked"]["files"] = vec![marked].into();
    let order: Order = order.try_into().unwrap();
    for (path, least, name) in [
        (
            "crates/nucifraga-contracts/src/a.rs",
            95,
            "nucifraga-contracts",
        ),
        (
            "crates/nucifraga-evidence/src/a.rs",
            95,
            "nucifraga-evidence",
        ),
        ("crates/nucifraga-memory/src/a.rs", 85, "nucifraga-memory"),
        ("crates/nucifraga-store/src/a.rs", 85, "nucifraga-store"),
        (marked, 95, marked),
        ("xtask/src/a.rs", 85, "xtask"),
        ("verify/src/a.rs", 85, "verify"),
    ] {
        let sources = [source(path, "struct A;")];
        let check = |run| {
            coverage::check(&export(path, run), Path::new("/root"), &order, &sources).unwrap()
        };
        assert!(check(least).is_empty(), "{path}");
        assert_one(
            &check(least - 1),
            &["TST-2.1", &format!("{name}: "), &format!("{least} %")],
        );
    }
}

#[test]
fn tst_2_1_the_code_of_the_tests_is_not_counted() {
    let path = "crates/nucifraga-kernel/src/lib.rs";
    let code = format!(
        "struct A;\n#[cfg(test)]\nmod tests {{{}}}\n",
        "\n".repeat(120)
    );
    let check = |code: &str, path: &str| {
        coverage::check(
            &export(path, 1),
            Path::new("/root"),
            &order(),
            &[source(path, code)],
        )
        .unwrap()
    };
    assert!(check(&code, path).is_empty());
    let pages = [
        page(path, "#[cfg(test)]\nmod tests;"),
        page("crates/nucifraga-kernel/src/tests.rs", "struct A;"),
    ];
    let export = export("crates/nucifraga-kernel/src/tests.rs", 1);
    let brought = sources(&pages, &[]);
    assert!(
        coverage::check(&export, Path::new("/root"), &order(), &brought)
            .unwrap()
            .is_empty()
    );
    assert!(coverage::check("nothing", Path::new("/root"), &order(), &[]).is_err());
}
