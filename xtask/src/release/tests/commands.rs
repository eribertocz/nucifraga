use std::fs;
use std::path::Path;

use crate::checks::tests::context;
use crate::checks::{Context, Place};
use crate::finding::Finding;
use crate::problem::Problem;
use crate::release::platforms::Platform;
use crate::release::{HELP, Release, elsewhere, run};
use crate::repository::Repository;
use crate::tests::invented::Invented;

const MANIFEST: &str = "[workspace.package]\nversion = \"0.1.0\"\nrepository = \"https://github.com/invented/invented\"\n";

/// A repository with these files, and an order there: what it finds and what it writes.
fn order(
    invented: &Invented,
    words: &[&str],
    ask: fn(&str) -> Result<String, Problem>,
) -> (Result<Vec<Finding>, String>, String) {
    let context = Context {
        ask,
        ..context(Repository::new(invented.repository.root()), Place::Ci)
    };
    let mut screen = Vec::new();
    let ended = run(words, &context, &mut screen);
    let ended = ended.map_err(|problem| problem.to_string());
    (ended, String::from_utf8(screen).unwrap())
}

fn silent(address: &str) -> Result<String, Problem> {
    Err(Problem::new(address, "no answer"))
}

/// The path of something of the repository, as it is written in an order.
fn path(invented: &Invented, name: &str) -> String {
    invented.repository.root().join(name).display().to_string()
}

#[test]
fn cin_1_1_an_order_of_the_release_that_does_not_exist_is_refused() {
    let invented = Invented::new(&[("Cargo.toml", MANIFEST)]);
    for words in [
        &["other"][..],
        &["ready"],
        &["check", "a", "b", "perhaps"],
        &["signer", "a", "b", "perhaps"],
        &["send", "a"],
        &["try"],
    ] {
        let (ended, said) = order(&invented, words, silent);
        let refused = ended.unwrap_err();
        assert!(
            refused.contains("does not exist") && refused.contains(HELP),
            "{refused}"
        );
        assert_eq!(said, "");
    }
}

#[test]
fn cin_2_1_without_the_host_nothing_is_ready_and_nothing_is_sent() {
    let invented = Invented::new(&[("Cargo.toml", MANIFEST), ("release/a.zip", "")]);
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let (release, images) = (path(&invented, "release"), path(&invented, "images"));
    for words in [&["ready", "v0.1.0"][..], &["send", &release, &images]] {
        let (ended, said) = order(&invented, words, silent);
        assert!(ended.unwrap_err().contains("no answer"), "{words:?}");
        assert_eq!(said, "");
    }
}

#[test]
fn thr_4_6_the_comparison_of_two_builds_is_written_beside_the_first() {
    let program = Platform::here().unwrap().program();
    let files = [format!("first/{program}"), format!("second/{program}")];
    let invented = Invented::new(&[
        ("Cargo.toml", MANIFEST),
        (&files[0], "invented"),
        (&files[1], "invented"),
    ]);
    let (first, second) = (path(&invented, "first"), path(&invented, "second"));
    let (ended, _) = order(&invented, &["compare", &first, &second], silent);
    assert_eq!(ended.unwrap().len(), 0);
    let said = fs::read_to_string(Path::new(&first).join("second-build.txt")).unwrap();
    assert!(
        said.ends_with(": the second build gives the same 8 bytes\n"),
        "{said}"
    );
}

#[test]
fn cin_1_3_every_file_of_c6_is_signed_and_the_ci_is_told_which() {
    let invented = Invented::new(&[
        ("Cargo.toml", MANIFEST),
        ("release/nucifraga-0.1.0-release.json", ""),
        ("release/nucifraga-0.1.0-second-build.txt", ""),
        ("release/nucifraga-0.1.0-sha256sums.txt", ""),
    ]);
    let (ended, said) = order(&invented, &["signed", &path(&invented, "release")], silent);
    assert_eq!(ended.unwrap().len(), 0);
    let expected = "files=[\"nucifraga-0.1.0-release.json\",\"nucifraga-0.1.0-sha256sums.txt\"]\n";
    assert_eq!(said, expected);
}

/// The error is that of the program, by its name, and not any other.
#[test]
fn del_3_2_a_program_that_is_not_there_is_named_in_the_error() {
    let sheet = crate::tests::invented::this_repository();
    let sheet = sheet.read("packaging/sheet.json").unwrap();
    let invented = Invented::new(&[("Cargo.toml", MANIFEST), ("packaging/sheet.json", &sheet)]);
    let (build, place) = (path(&invented, "build"), path(&invented, "place"));
    let program = Path::new(&build).join(Platform::here().unwrap().program());
    let program = program.display().to_string();
    for words in [
        &["try", &build, &place][..],
        &["random", &build, &place, "1", "7"],
    ] {
        let refused = order(&invented, words, silent).0.unwrap_err();
        assert!(refused.starts_with(&program), "{refused}");
    }
}

#[test]
fn thr_4_5_a_time_that_is_not_a_number_is_named_in_the_error() {
    let invented = Invented::new(&[("Cargo.toml", MANIFEST)]);
    let words = ["random", "build", "place", "a", "7"];
    let refused = order(&invented, &words, silent).0.unwrap_err();
    assert!(refused.starts_with("a: "), "{refused}");
}

#[test]
fn del_1_1_a_checker_that_is_not_there_is_named_in_the_error() {
    let invented = Invented::new(&[("Cargo.toml", MANIFEST)]);
    let (checker, folder) = (path(&invented, "checker"), path(&invented, "release"));
    for signed in ["signed", "unsigned"] {
        let refused = order(&invented, &["check", &checker, &folder, signed], silent);
        let refused = refused.0.unwrap_err();
        assert!(
            refused.starts_with(&format!("{checker} check ")),
            "{refused}"
        );
    }
}

#[test]
fn del_1_1_what_packs_says_elsewhere_that_it_is_only_of_linux() {
    let release = Release {
        version: "0.1.0".to_owned(),
        commit: String::new(),
        repository: String::new(),
    };
    let nowhere = Path::new("nowhere");
    let repository = Repository::new(nowhere);
    let answers = [
        (
            "assemble",
            elsewhere::assemble(&repository, &release, nowhere, nowhere),
        ),
        ("images", elsewhere::images(&release, nowhere, nowhere)),
        (
            "contain",
            elsewhere::contain(&repository, &release, nowhere),
        ),
    ];
    for (order, answer) in answers {
        let refused = answer.unwrap_err().to_string();
        assert!(
            refused.starts_with(&format!("{order}: only on Linux")),
            "{refused}"
        );
        // The list of the orders says it too.
        let line = HELP
            .lines()
            .find(|line| line.contains(&format!("release {order} ")))
            .unwrap();
        assert!(line.contains("only on Linux"), "{line}");
    }
}
