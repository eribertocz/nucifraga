use super::{
    Member, Order, check_crates, check_folders, check_libraries, check_module_names,
    check_pure_crates, check_purity, check_trusted, compare_crates, read_members,
};
use crate::finding::Finding;
use crate::tests::invented::{Invented, assert_one, page, source, this_repository, told};

const WORKSPACE: &str = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n";

fn order() -> Order {
    Order::read(&this_repository()).unwrap()
}

fn manifest(name: &str, dependencies: &str) -> String {
    format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n[dependencies]\n{dependencies}")
}

/// An invented workspace with these crates and what each one depends on.
fn workspace(crates: &[(&str, &str)]) -> Invented {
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
    invented
}

fn members(crates: &[(&str, &str)]) -> Vec<Member> {
    read_members(&workspace(crates).repository).unwrap()
}

fn check(crates: &[(&str, &str)]) -> Vec<Finding> {
    let invented = workspace(crates);
    let members = read_members(&invented.repository).unwrap();
    check_crates(&order(), &members, invented.repository.root())
}

/// An order that says that this crate names this library.
fn order_with(library: &str, owner: &str) -> Order {
    let text = this_repository().read("architecture/order.toml").unwrap();
    Order::of_text(&format!(
        "{text}\n[[library]]\nname = \"{library}\"\ncrate = \"{owner}\"\n"
    ))
    .unwrap()
}

#[test]
fn arc_2_1_a_lower_crate_that_names_a_higher_one_is_refused_with_both() {
    let up = "nucifraga-models = { path = \"../nucifraga-models\" }";
    let findings = check(&[("nucifraga-kernel", up), ("nucifraga-models", "")]);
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
    let findings = check(&[("nucifraga-audit", beside), ("nucifraga-store", "")]);
    assert_one(
        &findings,
        &["ARC-2.1", "nucifraga-audit", "nucifraga-store"],
    );

    let down = "nucifraga-kernel = { path = \"../nucifraga-kernel\" }";
    assert!(check(&[("nucifraga-store", down), ("nucifraga-kernel", "")]).is_empty());
}

#[test]
fn arc_2_1_a_dependency_only_for_tests_counts_too() {
    let up = "[dev-dependencies]\nnucifraga-models = { path = \"../nucifraga-models\" }";
    let findings = check(&[("nucifraga-kernel", up), ("nucifraga-models", "")]);
    assert_one(
        &findings,
        &["ARC-2.1", "nucifraga-kernel", "nucifraga-models"],
    );
}

#[test]
fn arc_2_1_a_crate_out_of_the_order_is_refused() {
    let unknown = "nucifraga-other = { path = \"../nucifraga-other\" }";
    let findings = told(&check(&[
        ("nucifraga-store", unknown),
        ("nucifraga-other", ""),
    ]));
    assert_eq!(findings.len(), 2, "{findings:?}");
    assert!(findings.iter().all(|one| one.contains("nucifraga-other")));
}

#[test]
fn arc_2_1_the_order_is_that_of_the_table_of_the_specification() {
    let overview = "## ARC-2 Components\n\n| Layer | Crate | Owns |\n|---|---|---|\n| 0 | `nucifraga-contracts` | a |\n| 8 | `nucifraga-store`, `-audit` | b |\n\n## ARC-3 Growing\n| 9 | `other` | c |\n";
    let order = |layer: u8| {
        let text = this_repository().read("architecture/order.toml").unwrap();
        let (_, rest) = text.split_once("# Libraries that more").unwrap();
        Order::of_text(&format!("[[layer]]\nnumber = 0\ncrates = [\"nucifraga-contracts\"]\n[[layer]]\nnumber = {layer}\ncrates = [\"nucifraga-store\", \"nucifraga-audit\"]\n#{rest}")).unwrap()
    };
    let compare = |now: u8, before: Option<u8>, overview: &str| {
        let before = before.map(&order);
        let differences = compare_crates(&order(now), before.as_ref(), overview);
        differences
            .into_iter()
            .map(|one| (one.finding.to_string(), one.touched))
            .collect::<Vec<_>>()
    };
    assert!(compare(8, None, overview).is_empty());
    let without = compare(8, Some(8), &overview.replace(", `-audit`", ""));
    assert!(
        without.len() == 1 && without[0].0.contains("nucifraga-audit in layer 8") && !without[0].1,
        "{without:?}"
    );
    // The two crates of another layer are told by each side, and only a change that moves them answers for it.
    let moved = compare(7, Some(8), overview);
    assert!(
        moved.len() == 4 && moved.iter().all(|(_, touched)| *touched),
        "{moved:?}"
    );
    assert!(
        compare(7, Some(7), overview)
            .iter()
            .all(|(_, touched)| !touched)
    );
    assert!(
        compare(7, None, overview)
            .iter()
            .all(|(_, touched)| *touched)
    );
}

#[test]
fn arc_2_1_each_folder_of_the_crates_has_the_name_of_one() {
    let files = |names: &[&str]| {
        names
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>()
    };
    let good = files(&[
        "crates/nucifraga-kernel/src/lib.rs",
        "crates/README.md",
        "docs/a/b.md",
    ]);
    assert!(check_folders(&order(), &good).is_empty());
    for folder in ["crates/kernel", "crates/helper"] {
        let bad = files(&[
            &format!("{folder}/Cargo.toml"),
            &format!("{folder}/src/lib.rs"),
        ]);
        assert_one(&check_folders(&order(), &bad), &["ARC-2.1", folder]);
    }
}

#[test]
fn arc_2_1_a_crate_has_its_only_place_with_all_its_code() {
    let with = |folder: &str, name: &str, rest: &str| {
        let members = format!("[workspace]\nresolver = \"3\"\nmembers = [\"{folder}\"]\n");
        let invented = Invented::new(&[
            ("Cargo.toml", &members),
            (
                &format!("{folder}/Cargo.toml"),
                &format!("[package]\nname = \"{name}\"\n{rest}"),
            ),
            (&format!("{folder}/src/lib.rs"), ""),
            ("shared/evidence.rs", ""),
        ]);
        let members = read_members(&invented.repository).unwrap();
        check_crates(&order(), &members, invented.repository.root())
    };
    assert!(with("crates/nucifraga-kernel", "nucifraga-kernel", "").is_empty());
    assert!(with("xtask/nucifraga-libraries", "nucifraga-libraries", "").is_empty());
    for folder in [
        "crates/nucifraga-kernel2",
        "pieces/nucifraga-kernel",
        "xtask/nucifraga-kernel",
    ] {
        let found = told(&with(folder, "nucifraga-kernel", ""));
        assert!(
            !found.is_empty()
                && found
                    .iter()
                    .all(|one| one.contains("crates/nucifraga-kernel, its only place")),
            "{found:?}"
        );
    }
    let elsewhere = with(
        "crates/nucifraga-evidence",
        "nucifraga-evidence",
        "[lib]\npath = \"../../shared/evidence.rs\"\n",
    );
    assert_one(
        &elsewhere,
        &["ARC-2.1", "nucifraga-evidence", "shared/evidence.rs"],
    );
}

#[test]
fn arc_2_3_a_library_is_named_only_by_the_crate_of_its_row() {
    let library = "bigdecimal = \"=0.4.11\"";
    let two = members(&[("nucifraga-store", library), ("nucifraga", library)]);
    let of_store = order_with("bigdecimal", "nucifraga-store");
    assert_one(
        &check_libraries(&of_store, &two, &[]),
        &["ARC-2.3", "nucifraga: ", "`bigdecimal`"],
    );
    let one = members(&[("nucifraga-store", library)]);
    assert!(check_libraries(&of_store, &one, &[]).is_empty());
    assert_one(
        &check_libraries(&order(), &one, &[]),
        &["ARC-2.3", "nucifraga-store", "does not say it"],
    );
    let twice = order_with("serde", "nucifraga-store");
    assert_one(
        &check_libraries(&twice, &[], &[]),
        &["ARC-2.3", "`serde` is in it twice"],
    );
}

#[test]
fn arc_2_3_a_shared_library_is_named_only_by_those_of_its_list() {
    let check = |crates: &[(&str, &str)]| check_libraries(&order(), &members(crates), &[]);
    let everywhere = "serde = \"=1.0.230\"";
    assert!(
        check(&[
            ("nucifraga-store", everywhere),
            ("nucifraga-labels", everywhere)
        ])
        .is_empty()
    );
    let high = "tokio = \"=1.54.1\"";
    assert_one(
        &check(&[("nucifraga-store", high), ("nucifraga-kernel", high)]),
        &["ARC-2.3", "nucifraga-kernel", "tokio"],
    );
    let listed = "aws-lc-rs = \"=1.20.0\"";
    assert_one(
        &check(&[("nucifraga-store", listed), ("nucifraga-api", listed)]),
        &["ARC-2.3", "nucifraga-api", "aws-lc-rs"],
    );
}

#[test]
fn arc_2_3_a_library_is_not_given_to_the_other_crates() {
    let ports = members(&[("nucifraga-ports", "bigdecimal = \"=0.4.11\"")]);
    let order = order_with("bigdecimal", "nucifraga-ports");
    let check = |code: &str| {
        check_libraries(
            &order,
            &ports,
            &[source("crates/nucifraga-ports/src/lib.rs", code)],
        )
    };
    for code in [
        "pub use bigdecimal;",
        "pub use bigdecimal::civil::Date;",
        "pub use {crate::a, bigdecimal as time};",
        "pub extern crate bigdecimal;",
    ] {
        assert_one(
            &check(code),
            &["ARC-2.3", "nucifraga-ports/src/lib.rs:1", "`bigdecimal`"],
        );
    }
    assert!(check("use jiff::civil::Date;\npub use crate::day::Day;").is_empty());
}

#[test]
fn arc_2_3_the_contracts_name_only_the_hashes_of_the_cryptography() {
    let good = source(
        "crates/nucifraga-contracts/src/a.rs",
        "use aws_lc_rs::digest;",
    );
    let bad = source(
        "crates/nucifraga-contracts/src/b.rs",
        "\nuse aws_lc_rs::{digest, rand};",
    );
    let elsewhere = source("crates/nucifraga-store/src/a.rs", "use aws_lc_rs::aead;");
    let findings = check_libraries(&order(), &[], &[good, bad, elsewhere]);
    assert_one(
        &findings,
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
    // Without the real marked files, which are not among these.
    let mut order = order();
    order.marked.files.clear();
    assert!(check_trusted(&order, &[kernel(9_999), labels()]).is_empty());
    assert_one(
        &check_trusted(&order, &[kernel(10_000), labels()]),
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
    let crates = members(&[("nucifraga-contracts", tests), ("nucifraga-store", tests)]);
    assert!(check_libraries(&order(), &crates, &[]).is_empty());
}

#[test]
fn arc_2_2_each_pure_crate_has_the_list_of_what_it_may_not_use() {
    let good = super::layers::PURE;
    let crate_of = |name: &str, list: Option<&str>| {
        let mut pages = vec![page(&format!("crates/{name}/Cargo.toml"), "")];
        pages.extend(list.map(|list| page(&format!("crates/{name}/clippy.toml"), list)));
        check_pure_crates(&order(), &pages)
    };
    assert!(crate_of("nucifraga-kernel", Some(good)).is_empty());
    assert_one(
        &crate_of("nucifraga-kernel", None),
        &["ARC-2.2", "crates/nucifraga-kernel", "pure.clippy.toml"],
    );
    let shorter = good.replace("    \"std::path::Path::exists\",\n", "");
    assert_one(
        &crate_of("nucifraga-mind", Some(&shorter)),
        &["ARC-2.2", "crates/nucifraga-mind"],
    );
    assert!(crate_of("nucifraga-store", None).is_empty());
    assert_one(
        &crate_of("nucifraga-store", Some(good)),
        &["TEC-1.3", "crates/nucifraga-store/clippy.toml"],
    );
}
