use super::{Measures, Unit, check_measures, compare, read};
use crate::change::Change;
use crate::tests::invented::{Invented, assert_one};

fn measures(unit: Unit, turns: &[u64]) -> Measures {
    Measures::from([(("read".to_owned(), unit), turns.to_vec())])
}

#[test]
fn prf_1_4_a_measure_10_percent_worse_is_refused() {
    let time = |turns: &[u64]| measures(Unit::Nanoseconds, turns);
    let main = [100, 90, 110];
    let worse = compare(time(&main), time(&[110, 101, 120]));
    assert_eq!(worse.len(), 1);
    assert!(
        worse[0].0 == "read" && worse[0].1.contains("from 100 to 110 nanoseconds"),
        "{worse:?}"
    );
    assert!(compare(time(&main), time(&[109, 101, 120])).is_empty());
    assert!(
        compare(time(&main), time(&[130, 100, 140])).is_empty(),
        "its best turn is as good as the main branch"
    );
    assert!(compare(time(&main), Measures::new()).is_empty());
    assert!(compare(Measures::new(), time(&main)).is_empty());
}

#[test]
fn prf_1_4_instructions_are_compared_and_not_time() {
    let count = |turns: &[u64]| measures(Unit::Instructions, turns);
    assert_eq!(compare(count(&[100]), count(&[99, 110, 111])).len(), 1);
    assert!(compare(count(&[100]), count(&[109])).is_empty());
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

fn bench(number: u32) -> String {
    format!("fn main() {{\n    println!(\"measure: read {number} instructions\");\n}}\n")
}

#[test]
fn prf_1_4_the_change_is_measured_against_the_main_branch_until_a_reason_is_written() {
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
    let check = || {
        let change = Change::read(&invented.repository, "issue-3-a", "main").unwrap();
        check_measures(&invented.repository, &change).unwrap()
    };
    assert!(check().is_empty());
    invented.write(&[(PATH, &bench(150))]);
    invented.commit("feat: more (#3)");
    assert_one(
        &check(),
        &[
            "PRF-1.4",
            "read: ",
            "from 100 to 150",
            "Slower: read: <reason>",
        ],
    );
    invented.commit("docs: say why (#3)\n\nSlower: read: it checks more");
    assert!(check().is_empty());
    assert!(!invented.repository.exists("target/main-branch"));
}
