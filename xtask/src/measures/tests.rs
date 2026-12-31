use std::time::Duration;

use super::{Measures, Unit, check_measures, compare, read};
use crate::change::{Branch, Change};
use crate::tests::invented::{Invented, assert_one};

/// What the bench of the storage says of a turn.
#[path = "../../../crates/nucifraga-store/benches/storage/of_95.rs"]
mod of_95;

fn measures(unit: Unit, turns: &[u64]) -> Measures {
    Measures::from([(("read".to_owned(), unit), turns.to_vec())])
}

#[test]
fn prf_1_4_a_measure_10_percent_worse_is_refused() {
    let time = |turns: &[u64]| measures(Unit::Nanoseconds, turns);
    let main = [100, 90, 110];
    let worse = compare(&time(&main), &time(&[110, 101, 120]));
    assert_eq!(worse.len(), 1);
    assert!(
        worse[0].0 == "read" && worse[0].1.contains("from 100 to 110 nanoseconds"),
        "{worse:?}"
    );
    assert!(compare(&time(&main), &time(&[109, 101, 120])).is_empty());
    assert!(
        compare(&time(&main), &time(&[130, 100, 140])).is_empty(),
        "its best turn is as good as the main branch"
    );
    assert!(compare(&Measures::new(), &time(&main)).is_empty());
}

/// Four rounds, one after another: each operation takes 100, and one of each so many, twice as much.
fn rounds(operations: u32, slow: impl Fn(u32) -> bool) -> Vec<Vec<Duration>> {
    let time = |number| Duration::from_nanos(if slow(number) { 200 } else { 100 });
    let one = |round: u32| {
        let first = operations.saturating_mul(round);
        (first..first.saturating_add(operations))
            .map(time)
            .collect()
    };
    (0..4).map(one).collect()
}

#[test]
fn prf_1_4_what_is_slower_every_few_operations_is_seen() {
    for operations in [25_u32, 500] {
        for every in 2..=12 {
            let turn = of_95::of_95(&rounds(operations, |number| number % every == 0));
            assert_eq!(turn.as_nanos(), 200, "1 of {every}, of {operations}");
        }
    }
}

#[test]
fn prf_1_4_a_hiccup_of_the_computer_does_not_move_a_turn() {
    for operations in [25_u32, 500] {
        // From the middle of the first round to the end of the third one.
        let hiccup = operations / 2..operations.saturating_mul(3);
        let turn = of_95::of_95(&rounds(operations, |number| hiccup.contains(&number)));
        assert_eq!(turn.as_nanos(), 100, "of {operations}");
    }
}

/// Invented turns, in microseconds, like those of the reads of #122. One turn of each had a hiccup.
const ONE_BUILD: [u64; 10] = [
    14_946, 14_871, 15_110, 14_802, 14_990, 21_300, 14_760, 14_930, 15_040, 14_850,
];
const THE_SAME_BUILD: [u64; 10] = [
    15_068, 14_790, 14_905, 15_190, 14_840, 14_960, 14_880, 19_700, 14_770, 15_020,
];

#[test]
fn prf_1_4_two_equal_builds_pass_and_one_10_percent_slower_fails() {
    let time = |turns: &[u64]| measures(Unit::Nanoseconds, turns);
    let slower = |turns: [u64; 10]| turns.map(|turn| turn * 110 / 100 + 1);
    for (main, change) in [(ONE_BUILD, THE_SAME_BUILD), (THE_SAME_BUILD, ONE_BUILD)] {
        assert!(compare(&time(&main), &time(&change)).is_empty());
        assert_eq!(compare(&time(&main), &time(&slower(main))).len(), 1);
    }
}

#[test]
fn prf_1_3_a_measure_that_improves_does_not_excuse_another_one() {
    let two = |read: u64, append: u64| {
        let of = |name: &str, time| ((name.to_owned(), Unit::Nanoseconds), vec![time]);
        Measures::from([of("read", read), of("append", append)])
    };
    let main = two(100, 100);
    for change in [two(50, 110), measures(Unit::Nanoseconds, &[50])] {
        let worse = compare(&main, &change);
        assert!(worse.len() == 1 && worse[0].0 == "append", "{worse:?}");
    }
}

#[test]
fn prf_1_4_a_measure_that_disappears_is_told() {
    let gone = compare(&measures(Unit::Nanoseconds, &[100]), &Measures::new());
    assert!(
        gone.len() == 1 && gone[0].1.contains("the change does not"),
        "{gone:?}"
    );
}

#[test]
fn prf_1_4_where_instructions_are_counted_time_is_not_looked_at() {
    let both = |time: u64| {
        let mut both = measures(Unit::Instructions, &[100]);
        both.extend(measures(Unit::Nanoseconds, &[time]));
        both
    };
    assert!(compare(&both(100), &both(150)).is_empty());
    assert_eq!(
        compare(&both(100), &measures(Unit::Nanoseconds, &[100])).len(),
        1
    );
}

#[test]
fn prf_1_4_instructions_are_compared_and_not_time() {
    let count = |turns: &[u64]| measures(Unit::Instructions, turns);
    assert_eq!(compare(&count(&[100]), &count(&[99, 110, 111])).len(), 1);
    assert!(compare(&count(&[100]), &count(&[109])).is_empty());
}

#[test]
fn prf_1_4_a_line_with_another_form_is_not_a_measure() {
    assert_eq!(
        read("read 5 nanoseconds"),
        Some((("read".to_owned(), Unit::Nanoseconds), 5))
    );
    for line in [
        "read",
        "read five nanoseconds",
        "read 5 ms",
        "read 5 nanoseconds more",
    ] {
        assert_eq!(read(line), None, "{line}");
    }
}

const PATH: &str = "crates/a/benches/speed.rs";

/// A bench that writes its measure, and leaves a letter in a file of the folder for each turn.
fn bench(number: u32) -> String {
    format!(
        "use std::io::Write;\nfn main() {{\n    let place = concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../target/turns\");\n    let file = std::fs::OpenOptions::new().append(true).create(true).open(place);\n    file.unwrap().write_all(b\"a\").unwrap();\n    println!(\"measure: read {number} instructions\");\n}}\n"
    )
}

/// A repository with that bench in its main branch, and in the branch of an issue.
fn with_bench() -> Invented {
    let invented = Invented::new(&[
        (
            "Cargo.toml",
            "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\"]\n",
        ),
        (".gitignore", "target\n"),
        (
            "crates/a/Cargo.toml",
            "[package]\nname = \"a\"\nedition = \"2024\"\n[[bench]]\nname = \"speed\"\nharness = false\n",
        ),
        ("crates/a/src/lib.rs", ""),
        (PATH, &bench(100)),
    ]);
    invented.git(&["checkout", "--quiet", "-b", "issue-3-a"]);
    invented
}

fn check(invented: &Invented) -> Vec<crate::finding::Finding> {
    let change = Change::read(&invented.repository, Branch::Issue(3), "main").unwrap();
    check_measures(&invented.repository, &change).unwrap()
}

#[test]
fn prf_1_4_the_change_is_measured_against_the_main_branch_until_a_reason_is_written() {
    let invented = with_bench();
    assert!(check(&invented).is_empty());
    invented.write(&[(PATH, &bench(150))]);
    invented.commit("feat: more (#3)");
    assert_one(
        &check(&invented),
        &[
            "PRF-1.4",
            "read: ",
            "from 100 to 150",
            "Slower: read: <reason>",
        ],
    );
    assert_eq!(invented.repository.read("target/turns").unwrap().len(), 10);
    invented.commit("docs: say why (#3)\n\nSlower: read: it checks more");
    assert!(check(&invented).is_empty());
    assert!(!invented.repository.exists("target/main-branch"));
}

#[test]
fn prf_1_4_taking_the_bench_away_does_not_avoid_the_measure() {
    let invented = with_bench();
    let manifest = "[package]\nname = \"a\"\nedition = \"2024\"\nautobenches = false\n";
    invented.write(&[("crates/a/Cargo.toml", manifest)]);
    invented.commit("feat: less (#3)");
    assert_one(
        &check(&invented),
        &["PRF-1.4", "read: ", "the change does not"],
    );
}

/// Cut while it is removed: the folder is there and git no longer knows it. And cut before: git knows it.
#[test]
fn eng_1_15_the_copy_that_a_cut_run_leaves_is_always_removed() {
    let invented = with_bench();
    invented.commit("feat: nothing (#3)");
    invented.write(&[("target/main-branch/Cargo.toml", "half removed")]);
    assert!(check(&invented).is_empty());
    let place = invented.repository.root().join("target/main-branch");
    invented.git(&[
        "worktree",
        "add",
        "--quiet",
        "--detach",
        &place.to_string_lossy(),
        "main",
    ]);
    std::fs::remove_file(place.join(".git")).unwrap();
    assert!(check(&invented).is_empty());
    assert!(!place.exists());
}
