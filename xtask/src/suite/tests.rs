use std::path::Path;

use super::{check_suite, coverage, output};
use crate::architecture::Order;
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
    told(&check_suite(&invented.repository, &order(), &sources).unwrap())
}

const HALF: &str = "pub fn sign(number: i8) -> &'static str {\n    if number < 0 {\n        \"minus\"\n    } else {\n        \"plus\"\n    }\n}\n";

fn with_test(test: &str) -> String {
    format!(
        "{HALF}#[cfg(test)]\nmod tests {{\n    #[test]\n    fn one() {{\n        {test}\n    }}\n}}\n"
    )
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
