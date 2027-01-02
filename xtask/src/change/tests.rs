use super::{
    Branch, Change, Commit, Issue, check_branch, check_commits, check_files, check_proof,
    check_reviews, check_sides, only_text, reasons_for_slower, specification,
};
use crate::architecture::Order;
use crate::tests::invented::{Invented, assert_one, source, this_repository, told};

fn files(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn commit(message: &str) -> Commit {
    Commit {
        hash: "0123456789abcdef".to_owned(),
        message: message.to_owned(),
    }
}

#[test]
fn flu_3_2_a_branch_with_another_name_is_refused() {
    for name in [
        "feature/x",
        "issue-x",
        "issue-3",
        "issue-3-",
        "issue-03-a",
        "issue-3-Name",
        "spec/",
        "spec/a/b",
        "master",
        "",
    ] {
        assert_one(
            check_branch(&Branch::of_change(name)).as_slice(),
            &["FLU-3.2", name],
        );
    }
    assert_eq!(
        Branch::of_change("issue-3-repository-and-ci"),
        Branch::Issue(3)
    );
    assert_eq!(Branch::of_change("spec/prepare-0.1"), Branch::Specification);
    // The main branch is never sent as a change: from a fork it would escape every rule.
    assert_one(
        check_branch(&Branch::of_change("main")).as_slice(),
        &["FLU-3.2", "main"],
    );
    assert_eq!(Branch::of_here("main"), Branch::Main);
    assert_eq!(Branch::of_here("issue-3-a"), Branch::Issue(3));
}

#[test]
fn flu_3_2_a_commit_without_its_form_is_refused() {
    for message in [
        "Add a thing (#3)",
        "feat add (#3)",
        "feature: add (#3)",
        "feat(): add (#3)",
        "feat(a: add (#3)",
        "feat:  (#3)",
    ] {
        assert_one(
            &check_commits(&[commit(message)], &Branch::Issue(3)),
            &["FLU-3.2", "0123456789", "Conventional"],
        );
    }
    for message in ["feat: add a thing (#3)", "fix(store)!: cut it\n\nCloses #3"] {
        assert!(
            check_commits(&[commit(message)], &Branch::Issue(3)).is_empty(),
            "{message}"
        );
    }
}

#[test]
fn flu_3_2_a_commit_without_its_issue_is_refused() {
    for message in ["feat: add", "feat: add (#31)", "feat: add 3"] {
        assert_one(
            &check_commits(&[commit(message)], &Branch::Issue(3)),
            &["FLU-3.2", "#3"],
        );
    }
    assert!(check_commits(&[commit("docs: correct a rule")], &Branch::Specification).is_empty());
}

#[test]
fn flu_3_3_each_side_changed_from_the_other_is_refused() {
    let scope = specification(&this_repository()).unwrap();
    let both = files(&["AGENTS.md", "spec/roadmap.md", "xtask/src/main.rs"]);
    let from_issue = told(&check_sides(&both, &Branch::Issue(3), &scope));
    assert_eq!(from_issue.len(), 2);
    assert!(
        from_issue[0].starts_with("AGENTS.md: ") && from_issue[1].starts_with("spec/roadmap.md: ")
    );
    assert_one(
        &check_sides(&both, &Branch::Specification, &scope),
        &["FLU-3.3", "xtask/src/main.rs"],
    );
    assert!(check_sides(&files(&["specification.md"]), &Branch::Issue(3), &scope).is_empty());
}

#[test]
fn flu_3_3_an_empty_list_is_not_taken_as_good() {
    let invented = Invented::new(&[(".github/specification-scope.txt", "\n")]);
    assert!(specification(&invented.repository).is_err());
}

const ISSUE: &str = "\
## Version and plan

Issue A of [`plans/0.1.md`](https://example.com/plans/0.1.md).

## Rules

ENG-1.1, ENG-1.2, FLU-1.2, FLU-1.5.

If a rule differs, stop (FLU-5.2).

## Files

- `Cargo.toml`, `clippy.toml`, `deny.toml`, `rust-toolchain.toml`
- `xtask/`, only to compare, and never `spec/`
- the pages of `docs/`
- `Cargo.lock`, `NOTICES`

Nothing else.

## Reviews

Of `other/`.
";

#[test]
fn cin_1_4_a_file_outside_the_files_of_the_issue_is_refused() {
    let issue = Issue::new(3, ISSUE);
    let good = files(&[
        "Cargo.lock",
        "Cargo.toml",
        "clippy.toml",
        "deny.toml",
        "rust-toolchain.toml",
        "xtask/src/a.rs",
    ]);
    assert_eq!(told(&check_files(&good, &issue)), [""; 0]);
    for file in [
        "other/a.rs",
        "xtask.rs",
        "crates/xtask/a.rs",
        "build.rs",
        "spec/a.md",
        "docs/a.md",
    ] {
        assert_one(
            &check_files(&files(&[file]), &issue),
            &["CIN-1.4", file, "#3"],
        );
    }
    let narrow = Issue::new(4, "## Files\n\n- `Cargo.toml`\n");
    assert_one(
        &check_files(&files(&["clippy.toml"]), &narrow),
        &["clippy.toml", "#4"],
    );
    assert_eq!(check_files(&good, &Issue::new(5, "")).len(), good.len());
}

#[test]
fn cin_1_1_a_rule_without_a_test_is_refused_unless_somebody_reviews_it() {
    let issue = Issue::new(3, ISSUE);
    assert_eq!(issue.rules(), ["ENG-1.1", "ENG-1.2", "FLU-1.2", "FLU-1.5"]);
    assert_eq!(issue.plan(), Some("plans/0.1.md"));
    let plan = "| ENG-1.1 | A file fails |\n| ENG-1.2 | Review against the glossary |\n| FLU-1.2 | It is named by the review |\n| FLU-1.5 | A tag fails |\n";
    let tested = source(
        "xtask/src/a.rs",
        "#[test]\nfn eng_1_1_a_file() {}\n#[test]\nfn flu_1_50_a() {}\nfn flu_1_5_a() {}",
    );
    assert_one(
        &check_proof(&issue, plan, &[tested]),
        &["FLU-1.5", "`flu_1_5`"],
    );
    assert_one(
        &check_proof(&Issue::new(3, ""), plan, &[]),
        &["#3", "no rule"],
    );
}

const TWO: &str = "## Reviews\n\n| Session | Commit | Result |\n|---|---|---|\n| one | 0123456 | nothing blocking |\n| two | `0123456789` | nothing blocking |\n\n- [ ] a";

#[test]
fn flu_1_3_what_asks_for_two_reviews_is_refused_with_one() {
    let order = Order::read(&this_repository()).unwrap();
    let commits = [commit("feat: a")];
    let cryptography = || {
        source(
            "crates/nucifraga-api/src/tls.rs",
            "use rustls::ServerConfig;",
        )
    };
    let check = |file: &str, body: &str| {
        check_reviews(
            &files(&[file]),
            std::slice::from_ref(&order),
            &[cryptography()],
            body,
            &commits,
        )
    };
    for file in [
        "crates/nucifraga-kernel/src/lib.rs",
        "crates/nucifraga-authority/src/lib.rs",
        "crates/nucifraga-identity/src/lib.rs",
        "crates/nucifraga-store/Cargo.toml",
        "crates/nucifraga-labels/src/lib.rs",
        "crates/nucifraga-api/src/tls.rs",
    ] {
        assert!(check(file, TWO).is_empty(), "{file}");
        assert_one(
            &check(file, &TWO.replace("two", "one")),
            &["FLU-1.3", file, "has 1"],
        );
        assert_one(
            &check(
                file,
                &TWO.replace("| one | 0123456 | nothing blocking |\n", ""),
            ),
            &["FLU-1.3", "has 1"],
        );
        assert_one(&check(file, ""), &["FLU-1.3", "has 0"]);
    }
    assert!(check("crates/nucifraga-api/src/lib.rs", "").is_empty());
    assert_one(
        &check(
            "crates/nucifraga-store/src/lib.rs",
            &TWO.replace("0123456 ", "abcdef0 "),
        ),
        &["FLU-1.3", "one", "abcdef0"],
    );
}

#[test]
fn flu_1_7_a_change_of_only_the_coverage_builds_nothing() {
    let coverage = ["coverage/0.1.md", "coverage/assignment.json"];
    assert!(only_text(&files(&coverage)));
    assert!(!only_text(&files(&["coverage/other.json"])));
    assert!(!only_text(&files(&["a/coverage/assignment.json"])));
    for contract in ["contracts/a.json", "contracts/a.md"] {
        assert!(!only_text(&files(&[contract])), "{contract}");
        assert!(!only_text(&files(&[coverage[1], contract])), "{contract}");
    }
}

#[test]
fn flu_1_7_a_change_of_only_text_builds_nothing() {
    assert!(only_text(&files(&["spec/a.md", "LICENSE"])));
    assert!(!only_text(&files(&["spec/a.md", "tools/all.py"])));
    // It is compared with the libraries, and only where things are built.
    assert!(!only_text(&files(&["NOTICES"])));
    for page in [
        "crates/nucifraga-mind/src/prompt.md",
        "xtask/a.md",
        "verify/src/a.md",
        "pieces/a/README.md",
    ] {
        assert!(!only_text(&files(&[page])), "{page}");
    }
}

#[test]
fn prf_1_4_a_reason_is_a_line_of_a_commit() {
    let reasons = reasons_for_slower(&[commit(
        "feat: a\n\nSlower: read: it checks more\nSlower: write: ",
    )]);
    assert_eq!(
        reasons.into_iter().collect::<Vec<_>>(),
        [("read".to_owned(), "it checks more".to_owned())]
    );
}

#[test]
fn cin_1_4_a_change_is_all_that_its_branch_adds() {
    let invented = Invented::new(&[("a.md", "a"), ("b.md", "b")]);
    invented.git(&["checkout", "--quiet", "-b", "issue-3-a"]);
    std::fs::remove_file(invented.repository.root().join("a.md")).unwrap();
    let hash = invented.commit("feat: one (#3)\n\nBody.");
    invented.write(&[("c.md", "c"), ("b.md", "other")]);
    let change = Change::read(&invented.repository, Branch::Issue(3), "main").unwrap();
    assert_eq!(change.files, ["a.md", "b.md", "c.md"]);
    assert_eq!(change.branch, Branch::Issue(3));
    assert_eq!(change.commits.len(), 1);
    assert_eq!(
        (
            change.commits[0].hash.as_str(),
            change.commits[0].message.trim()
        ),
        (hash.as_str(), "feat: one (#3)\n\nBody.")
    );
    assert!(Change::read(&invented.repository, Branch::Issue(3), "nothing").is_err());
}

#[test]
fn flu_1_3_a_review_that_says_no_does_not_count() {
    let order = [Order::read(&this_repository()).unwrap()];
    let check = |body: &str| {
        let changed = files(&["crates/nucifraga-kernel/src/lib.rs"]);
        check_reviews(&changed, &order, &[], body, &[commit("feat: a")])
    };
    for result in [
        "blocking: it fails",
        "not made yet",
        "",
        "nothing blocking but one",
    ] {
        let body = TWO.replacen("nothing blocking", result, 1);
        assert_one(&check(&body), &["FLU-1.3", "has 1"]);
    }
}

#[test]
fn flu_1_3_taking_a_crate_from_the_lists_does_not_take_away_its_reviews() {
    let text = this_repository().read("architecture/order.toml").unwrap();
    let before = Order::of_text(&text).unwrap();
    let (layers, lists) = text.split_once("# What has to be trusted").unwrap();
    let after = Order::of_text(&format!(
        "{layers}#{}",
        lists.replace("\"nucifraga-kernel\", ", "")
    ))
    .unwrap();
    let changed = files(&["crates/nucifraga-kernel/src/lib.rs"]);
    let check = |orders: &[Order]| check_reviews(&changed, orders, &[], "", &[]);
    assert!(check(&[after]).is_empty());
    let after = Order::of_text(&format!(
        "{layers}#{}",
        lists.replace("\"nucifraga-kernel\", ", "")
    ))
    .unwrap();
    assert_one(&check(&[after, before]), &["FLU-1.3", "nucifraga-kernel"]);
}
