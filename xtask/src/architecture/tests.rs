use super::{Order, check_crates, check_module_names, check_purity, check_trusted, read_members};
use crate::finding::Finding;
use crate::source::{Source, sources};
use crate::tests::invented::{Invented, assert_one, source, this_repository, told};

const WORKSPACE: &str = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n";

fn order() -> Order {
    Order::read(&this_repository()).unwrap()
}

fn manifest(name: &str, dependencies: &str) -> String {
    format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n[dependencies]\n{dependencies}")
}

/// The findings of an invented workspace with these crates and what each one depends on.
fn check(crates: &[(&str, &str)], sources: &[Source]) -> Vec<Finding> {
    let invented = Invented::new(&[("Cargo.toml", WORKSPACE)]);
    for (name, dependencies) in crates {
        let folder = format!("crates/{name}");
        invented.write(&[
            (
                &format!("{folder}/Cargo.toml"),
                &manifest(name, dependencies),
            ),
            (&format!("{folder}/src/lib.rs"), ""),
        ]);
    }
    let members = read_members(&invented.repository).unwrap();
    check_crates(&order(), &members, sources)
}

#[test]
fn arc_2_1_a_lower_crate_that_names_a_higher_one_is_refused_with_both() {
    let up = "nucifraga-models = { path = \"../nucifraga-models\" }";
    let findings = check(&[("nucifraga-kernel", up), ("nucifraga-models", "")], &[]);
    assert_one(
        &findings,
        &[
            "ARC-2.1",
            "nucifraga-kernel",
            "layer 3",
            "nucifraga-models",
            "layer 8",
        ],
    );

    let beside = "nucifraga-store = { path = \"../nucifraga-store\" }";
    let findings = check(&[("nucifraga-audit", beside), ("nucifraga-store", "")], &[]);
    assert_one(
        &findings,
        &["ARC-2.1", "nucifraga-audit", "nucifraga-store"],
    );

    let down = "nucifraga-kernel = { path = \"../nucifraga-kernel\" }";
    assert!(check(&[("nucifraga-store", down), ("nucifraga-kernel", "")], &[]).is_empty());
}

#[test]
fn arc_2_1_a_dependency_only_for_tests_counts_too() {
    let up = "[dev-dependencies]\nnucifraga-models = { path = \"../nucifraga-models\" }";
    let findings = check(&[("nucifraga-kernel", up), ("nucifraga-models", "")], &[]);
    assert_one(
        &findings,
        &["ARC-2.1", "nucifraga-kernel", "nucifraga-models"],
    );
}

#[test]
fn arc_2_1_a_crate_out_of_the_order_is_refused() {
    let unknown = "nucifraga-other = { path = \"../nucifraga-other\" }";
    let findings = told(&check(
        &[("nucifraga-store", unknown), ("nucifraga-other", "")],
        &[],
    ));
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(findings.iter().all(|one| one.contains("nucifraga-other")));
}

#[test]
fn arc_2_1_the_order_has_every_crate_of_the_specification() {
    let overview = this_repository()
        .read("spec/architecture/overview.md")
        .unwrap();
    let (_, after) = overview.split_once("## ARC-2 Components").unwrap();
    let (table, _) = after.split_once("\n- **").unwrap();
    let mut seen = 0;
    for row in table.lines().filter(|line| line.starts_with("| ")).skip(1) {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        for name in cells[2]
            .split(',')
            .map(|name| name.trim().trim_matches('`'))
        {
            let name = if name.starts_with('-') {
                format!("nucifraga{name}")
            } else {
                name.to_owned()
            };
            assert_eq!(order().layer_of(&name), cells[1].parse().ok(), "{name}");
            seen += 1;
        }
    }
    assert_eq!(seen, 26);
}

#[test]
fn arc_2_3_a_library_named_by_two_crates_is_refused() {
    let library = "jiff = \"=1.1.1\"";
    let findings = check(&[("nucifraga-store", library), ("nucifraga", library)], &[]);
    assert_one(
        &findings,
        &["ARC-2.3", "jiff", "nucifraga, nucifraga-store"],
    );
    assert!(check(&[("nucifraga-store", library)], &[]).is_empty());
}

#[test]
fn arc_2_3_a_shared_library_is_named_only_by_those_of_its_list() {
    let everywhere = "serde = \"=1.0.230\"";
    assert!(
        check(
            &[
                ("nucifraga-store", everywhere),
                ("nucifraga-labels", everywhere)
            ],
            &[]
        )
        .is_empty()
    );

    let high = "tokio = \"=1.54.1\"";
    let findings = check(
        &[("nucifraga-store", high), ("nucifraga-kernel", high)],
        &[],
    );
    assert_one(&findings, &["ARC-2.3", "nucifraga-kernel", "tokio"]);

    let listed = "aws-lc-rs = \"=1.20.0\"";
    let findings = check(
        &[("nucifraga-store", listed), ("nucifraga-api", listed)],
        &[],
    );
    assert_one(&findings, &["ARC-2.3", "nucifraga-api", "aws-lc-rs"]);
}

#[test]
fn arc_2_3_the_contracts_name_only_the_hashes_of_the_cryptography() {
    let good = source(
        "crates/nucifraga-contracts/src/a.rs",
        "use aws_lc_rs::digest;",
    );
    let bad = source(
        "crates/nucifraga-contracts/src/b.rs",
        "\nuse aws_lc_rs::aead;",
    );
    let elsewhere = source("crates/nucifraga-store/src/a.rs", "use aws_lc_rs::aead;");
    assert_one(
        &check_crates(&order(), &[], &[good, bad, elsewhere]),
        &["ARC-2.3", "nucifraga-contracts/src/b.rs:2", "digest"],
    );
}

#[test]
fn arc_2_2_a_clock_randomness_or_a_file_is_refused_up_to_layer_6() {
    for code in [
        "fn a() { let b = std::time::Instant::now(); }",
        "use std::time::SystemTime;",
        "fn a() { let b = jiff::Timestamp::now(); }",
        "fn a() { std::fs::read(\"b\"); }",
        "use std::{collections::{BTreeMap, BTreeSet}, fs};",
        "use std::{env::args, fmt};",
        "fn a() { uuid::Uuid::new_v4(); }",
        "use aws_lc_rs::rand;",
        "fn a() { println!(\"b\"); }",
        "use std::net::IpAddr;",
    ] {
        for owner in ["nucifraga-contracts", "nucifraga-mind"] {
            let path = format!("crates/{owner}/src/lib.rs");
            let findings = told(&check_purity(&order(), &[source(&path, code)]));
            assert!(!findings.is_empty(), "{code}");
            assert!(
                findings
                    .iter()
                    .all(|one| one.contains("ARC-2.2") && one.starts_with(&path))
            );
        }
        assert!(
            check_purity(
                &order(),
                &[source("crates/nucifraga-engine/src/lib.rs", code)]
            )
            .is_empty()
        );
    }
}

#[test]
fn arc_2_2_what_does_not_reach_outside_is_admitted() {
    let code = "use std::{fmt, collections::BTreeMap};\n// std::fs\nfn a() { let now = 1; f(\"std::fs\"); }\n#[cfg(test)]\nmod tests { use std::fs; }";
    assert!(
        check_purity(
            &order(),
            &[source("crates/nucifraga-kernel/src/lib.rs", code)]
        )
        .is_empty()
    );
}

#[test]
fn arc_2_6_the_name_of_a_module_is_refused_up_to_layer_7() {
    for code in [
        "struct FromAccipiter;",
        "const A: &str = \"mergus\";",
        "mod ornis_door {}",
    ] {
        let path = "crates/nucifraga-engine/src/lib.rs";
        assert_one(
            &check_module_names(&order(), &[source(path, code)]),
            &["ARC-2.6", path],
        );
        let adapter = source("crates/nucifraga-mergus/src/lib.rs", code);
        assert!(check_module_names(&order(), &[adapter]).is_empty());
    }
}

#[test]
fn arc_2_5_a_line_too_many_in_what_is_trusted_is_refused() {
    let lines = |count: usize| "struct A;\n".repeat(count);
    let kernel = |count| source("crates/nucifraga-kernel/src/lib.rs", &lines(count));
    let labels = || source("crates/nucifraga-labels/src/lib.rs", &lines(2_000));
    assert!(check_trusted(&order(), &[kernel(9_999), labels()]).is_empty());
    assert_one(
        &check_trusted(&order(), &[kernel(10_000), labels()]),
        &["ARC-2.5", "12000"],
    );
}

#[test]
fn arc_2_5_the_marked_files_have_their_own_maximum_and_exist() {
    let mut order = order();
    assert_eq!(
        (order.trusted.maximum, order.marked.maximum),
        (12_000, 6_000)
    );
    let path = "crates/nucifraga-store/src/keys.rs";
    order.marked.files = vec![path.to_owned()];
    let marked = |count| source(path, &"struct A;\n".repeat(count));
    assert!(check_trusted(&order, &[marked(5_999)]).is_empty());
    assert_one(
        &check_trusted(&order, &[marked(6_000)]),
        &["ARC-2.5", "6000"],
    );
    assert_one(
        &check_trusted(&order, &[]),
        &["ARC-2.5", path, "does not exist"],
    );
    assert!(order.marks(path) && !order.marks("crates/nucifraga-store/src/lib.rs"));

    let strange = "crates/nucifraga-api/src/lib.rs";
    order.marked.files = vec![strange.to_owned()];
    assert_one(
        &check_trusted(&order, &[source(strange, "")]),
        &["ARC-2.5", strange, "no marks"],
    );
}

#[test]
fn arc_2_1_this_repository_follows_its_order() {
    let repository = this_repository();
    let sources = sources(&repository.pages().unwrap(), &[]);
    let members = read_members(&repository).unwrap();
    assert!(members.iter().any(crate::architecture::Member::is_tool));
    assert_eq!(told(&check_crates(&order(), &members, &sources)), [""; 0]);
}

#[test]
fn arc_2_1_an_order_with_another_shape_is_said_with_its_file() {
    let invented = Invented::new(&[("architecture/order.toml", "layers = 1")]);
    let problem = Order::read(&invented.repository).err().unwrap().to_string();
    assert!(
        problem.starts_with("architecture/order.toml: "),
        "{problem}"
    );
}

#[test]
fn arc_2_3_a_library_that_only_the_tests_use_may_be_named_by_two_crates() {
    let tests = "[dev-dependencies]\nproptest = \"=1.12.0\"";
    let crates = [("nucifraga-contracts", tests), ("nucifraga-store", tests)];
    assert!(check(&crates, &[]).is_empty());

    let delivered = "jiff = \"=1.1.1\"";
    let of_tests = "[dev-dependencies]\njiff = \"=1.1.1\"";
    assert!(
        check(
            &[("nucifraga-store", delivered), ("nucifraga", of_tests)],
            &[]
        )
        .is_empty()
    );
}
