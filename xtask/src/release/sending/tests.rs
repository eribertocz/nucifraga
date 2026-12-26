use std::cell::RefCell;
use std::process::Command;

use super::send;
use crate::checks::tests::context;
use crate::checks::{Context, Place};
use crate::process::Ended;
use crate::release::Release;
use crate::repository::Repository;
use crate::tests::invented::{Invented, told};

const MANIFEST: &str = "[workspace.package]\nversion = \"0.1.0\"\nrepository = \"https://github.com/invented/invented\"\n";
const SUMS: &str = "nucifraga-0.1.0-sha256sums.txt";
const ARCHIVE: &str = "nucifraga-0.1.0-linux-arm64.tar.gz";
const SHEET: &str = "nucifraga-0.1.0-release.json";
/// In the order in which they are sent, after the image.
const FILES: [&str; 6] = [
    ARCHIVE,
    "nucifraga-0.1.0-linux-arm64.tar.gz.sigstore.json",
    SUMS,
    "nucifraga-0.1.0-sha256sums.txt.sigstore.json",
    "nucifraga-0.1.0-release.json.sigstore.json",
    SHEET,
];
/// The image of the folder, as the registry gives it back.
const LIST: &str = "{\"manifests\":[]}";

const EVERYTHING: usize = FILES.len() + 1;

/// What goes wrong outside.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Wrong {
    #[default]
    Nothing,
    /// The thing after so many fails and does not arrive.
    Cut(usize),
    /// It arrives, and its answer is lost.
    Unanswered(usize),
    /// It fails, and leaves an empty file with its name.
    Half(usize),
    /// It says that it went well, and nothing arrived. What comes after does.
    Lies(usize),
    /// The image fails, and from then on the registry does not answer.
    Silent,
    /// Everything arrives. The host does not list the last one yet.
    Late,
    /// Everything arrives, and somebody adds another file.
    Added,
    /// After so many files, the host does not answer.
    Mute(usize),
    /// The registry has another image in its place.
    OtherImage,
}

/// What the host and the registry have.
#[derive(Default)]
struct Outside {
    wrong: Wrong,
    /// How many things were tried since the last time.
    turns: usize,
    image: bool,
    /// Each file, and whether it is whole.
    files: Vec<(String, bool)>,
    orders: Vec<String>,
}

thread_local! {
    static OUTSIDE: RefCell<Outside> = RefCell::default();
}

/// An invented SHA-256: each name has its own.
fn digest(name: &str) -> String {
    format!("{:064x}", name.len())
}

/// What a file has: its name, except the checksums.
fn content(name: &str) -> String {
    if name == SUMS {
        [ARCHIVE, SHEET]
            .map(|name| format!("{}  {name}\n", digest(name)))
            .concat()
    } else {
        name.to_owned()
    }
}

/// The host, asked for its releases.
fn releases(_address: &str) -> Result<String, crate::problem::Problem> {
    let (wrong, mut files) = OUTSIDE.with_borrow(|outside| (outside.wrong, outside.files.clone()));
    match wrong {
        Wrong::Mute(at) if at <= files.len() => {
            return Err(crate::problem::Problem::new("gh api", "HTTP 503"));
        }
        Wrong::Late => files.retain(|(name, _)| name != SHEET),
        Wrong::Added if files.len() == FILES.len() => files.push(("other.zip".to_owned(), true)),
        _ => {}
    }
    let assets: Vec<String> = files
        .iter()
        .map(|(name, whole)| {
            let (state, size) = if *whole { ("uploaded", content(name).len()) } else { ("starter", 0) };
            let digest = digest(name);
            format!(
                "{{\"name\": \"{name}\", \"state\": \"{state}\", \"size\": {size}, \"digest\": \"sha256:{digest}\"}}"
            )
        })
        .collect();
    let assets = assets.join(", ");
    Ok(format!(
        "[{{\"tag_name\": \"v0.1.0\", \"draft\": false, \"prerelease\": true, \"assets\": [{assets}]}}]"
    ))
}

impl Outside {
    /// What `gh`, `skopeo` and `sha256sum` answer.
    fn answer(&mut self, command: &Command) -> (bool, String) {
        let mut words = vec![command.get_program().to_string_lossy().into_owned()];
        words.extend(
            command
                .get_args()
                .map(|word| word.to_string_lossy().into_owned()),
        );
        let file = words.last().unwrap().rsplit(['/', '\\']).next().unwrap();
        if words[0] == "sha256sum" {
            return (true, digest(file));
        }
        let line = words.join(" ");
        self.orders.push(line.clone());
        let is_an_image = words[0] == "skopeo";
        if line.starts_with("skopeo inspect ") {
            let silent = self.wrong == Wrong::Silent && self.orders.len() > 1;
            let absent = "level=fatal msg=\"Error parsing image name: reading manifest 0.1.0 in ghcr.io/invented/invented: manifest unknown\"";
            let errors = if silent { "503" } else { absent };
            let list = if self.wrong == Wrong::OtherImage {
                "{}"
            } else {
                LIST
            };
            return (
                self.image,
                if self.image { list } else { errors }.to_owned(),
            );
        }
        let turn = self.turns;
        self.turns = turn.saturating_add(1);
        let (success, arrives, whole) = match self.wrong {
            Wrong::Cut(at) if at == turn => (false, false, true),
            Wrong::Unanswered(at) if at == turn => (false, true, true),
            Wrong::Half(at) if at == turn => (false, !is_an_image, false),
            Wrong::Lies(at) if at == turn => (true, false, true),
            Wrong::Silent => (false, false, true),
            _ => (true, true, true),
        };
        if arrives && is_an_image {
            self.image = true;
        } else if arrives {
            self.files.push((file.to_owned(), whole));
        }
        (success, "no answer".to_owned())
    }
}

/// The files of an invented version.
fn version_with(files: &[&str]) -> Invented {
    let mut written = vec![("Cargo.toml".to_owned(), MANIFEST.to_owned())];
    let digest = "a".repeat(64);
    let index = format!("{{\"manifests\": [{{\"digest\": \"sha256:{digest}\"}}]}}");
    written.push(("images/index.json".to_owned(), index));
    written.push((format!("images/blobs/sha256/{digest}"), LIST.to_owned()));
    written.extend(
        files
            .iter()
            .map(|name| (format!("release/{name}"), content(name))),
    );
    let written: Vec<(&str, &str)> = written
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    Invented::new(&written)
}

/// Sends these files: what has to be corrected, or how it was cut, and what was written.
fn sent(files: &[&str], wrong: Wrong) -> (Result<Vec<String>, String>, String) {
    OUTSIDE.with_borrow_mut(|outside| {
        outside.wrong = wrong;
        outside.turns = 0;
        outside.orders.clear();
    });
    let invented = version_with(files);
    let root = invented.repository.root();
    let context = Context {
        ask: releases,
        ..context(Repository::new(root), Place::Ci)
    };
    let release = Release::read(&context.repository).unwrap();
    let mut screen = Vec::new();
    let mut run = |command: &mut Command| {
        let (success, said) = OUTSIDE.with_borrow_mut(|outside| outside.answer(command));
        let (output, errors) = if success {
            (said, String::new())
        } else {
            (String::new(), said)
        };
        Ok(Ended {
            success,
            output,
            errors,
        })
    };
    let (folder, images) = (root.join("release"), root.join("images"));
    let ended = send(&context, &release, &folder, &images, &mut run, &mut screen);
    let ended = ended
        .map(|found| told(&found))
        .map_err(|problem| problem.to_string());
    (ended, String::from_utf8(screen).unwrap())
}

/// The names of what the release has, and what the programs were asked for since the last time.
fn seen() -> (Vec<String>, Vec<String>) {
    OUTSIDE.with_borrow(|outside| {
        let names = outside.files.iter().map(|(name, _)| name.clone());
        (names.collect(), outside.orders.clone())
    })
}

/// Another host, where there is nothing.
fn anew() {
    drop(OUTSIDE.take());
}

/// A second turn sends nothing, because the number is used.
fn assert_used() {
    let (ended, said) = sent(&FILES, Wrong::Nothing);
    let findings = ended.unwrap();
    assert!(
        findings.iter().any(|one| one.contains("CIN-2.2")),
        "{findings:?}"
    );
    assert_eq!(said, "");
    let (_, orders) = seen();
    assert!(
        orders.iter().all(|one| one.starts_with("skopeo inspect ")),
        "{orders:?}"
    );
}

#[test]
fn cin_2_1_the_image_goes_first_and_the_sheet_last() {
    let (ended, said) = sent(&FILES, Wrong::Nothing);
    assert_eq!(ended, Ok(Vec::new()));
    let (files, orders) = seen();
    assert_eq!(files, FILES);
    let lines: Vec<String> = said.lines().map(str::to_owned).collect();
    let expected = std::iter::once("the image").chain(FILES);
    assert!(
        expected.eq(lines
            .iter()
            .map(|line| line.strip_prefix("sent: ").unwrap()))
    );
    // As they are, all the processors, and nothing is replaced.
    let copies = |line: &&String| line.starts_with("skopeo copy ");
    let copy = orders.iter().find(copies).unwrap();
    assert!(
        copy.starts_with("skopeo copy --all --preserve-digests oci:"),
        "{copy}"
    );
    assert!(
        copy.ends_with(":0.1.0 docker://ghcr.io/invented/invented:0.1.0"),
        "{copy}"
    );
    for order in orders.iter().filter(|line| line.starts_with("gh ")) {
        let begins = "gh release upload v0.1.0 --repo invented/invented ";
        let file = order.strip_prefix(begins).unwrap();
        assert!(!file.contains(' ') && !file.starts_with('-'), "{order}");
    }
}

#[test]
fn cin_2_1_a_version_of_which_something_arrived_is_never_sent_again() {
    for cut in 1..EVERYTHING {
        let (ended, said) = sent(&FILES, Wrong::Cut(cut));
        let refused = ended.unwrap_err();
        // What arrived was written before the next one was tried.
        assert_eq!(said.lines().count(), cut, "{said}");
        assert!(refused.contains("number is not used again"), "{refused}");
        let there = std::iter::once("the image").chain(FILES).take(cut);
        let there = there.collect::<Vec<_>>().join(", ");
        assert!(
            refused.ends_with(&format!("There are: {there}")),
            "{refused}"
        );
        assert!(!seen().0.iter().any(|file| file == SHEET));
        assert_used();
        anew();
    }
}

#[test]
fn cin_2_1_a_version_of_which_nothing_arrived_can_be_run_again() {
    let refused = sent(&FILES, Wrong::Cut(0)).0.unwrap_err();
    assert!(refused.contains("Nothing was sent"), "{refused}");
    assert!(refused.contains("it can be run again") && !refused.contains("not used again"));
    assert_eq!(sent(&FILES, Wrong::Nothing).0, Ok(Vec::new()));
    assert_eq!(seen().0, FILES);
}

#[test]
fn cin_2_1_what_is_not_known_is_said_so() {
    let refused = sent(&FILES, Wrong::Silent).0.unwrap_err();
    assert!(
        refused.contains("It is not known what there is"),
        "{refused}"
    );
    assert!(
        refused.contains("ghcr.io/invented/invented:0.1.0"),
        "{refused}"
    );
}

#[test]
fn cin_2_1_what_arrived_without_its_answer_is_told_as_it_is() {
    for lost in 0..EVERYTHING - 1 {
        let refused = sent(&FILES, Wrong::Unanswered(lost)).0.unwrap_err();
        let last = std::iter::once("the image").chain(FILES).nth(lost).unwrap();
        assert!(
            refused.ends_with(last) && refused.contains("not used again"),
            "{refused}"
        );
        assert_used();
        anew();
    }
    // With the sheet, everything is there and whole: it is a version.
    let (ended, said) = sent(&FILES, Wrong::Unanswered(EVERYTHING - 1));
    assert_eq!(ended, Ok(Vec::new()));
    assert_eq!(said.lines().count(), EVERYTHING);
}

#[test]
fn cin_2_1_a_sheet_that_did_not_arrive_whole_is_not_a_version() {
    let refused = sent(&FILES, Wrong::Half(EVERYTHING - 1)).0.unwrap_err();
    assert!(
        refused.contains("It is not a version") && refused.ends_with(SHEET),
        "{refused}"
    );
    assert_used();
}

#[test]
fn cin_2_1_after_the_sheet_it_is_said_that_the_version_may_be_complete() {
    for wrong in [Wrong::Late, Wrong::Added, Wrong::Mute(FILES.len())] {
        let refused = sent(&FILES, wrong).0.unwrap_err();
        assert_eq!(seen().0, FILES);
        assert!(
            refused.contains("The version may be complete"),
            "{wrong:?}: {refused}"
        );
        assert!(refused.contains("number is not used again"), "{refused}");
        assert!(refused.contains(SUMS), "{refused}");
        assert!(!refused.contains("It is not a version"), "{refused}");
        anew();
    }
}

#[test]
fn cin_2_1_a_host_that_does_not_answer_before_the_sheet_stops_it_and_it_is_told() {
    let refused = sent(&FILES, Wrong::Mute(FILES.len() - 1)).0.unwrap_err();
    assert!(
        refused.contains("503") && refused.contains("It is not known what there is"),
        "{refused}"
    );
    assert!(!seen().0.iter().any(|file| file == SHEET));
}

#[test]
fn cin_2_1_another_image_in_the_registry_is_noticed() {
    let refused = sent(&FILES, Wrong::OtherImage).0.unwrap_err();
    assert!(refused.contains("another image"), "{refused}");
    assert!(seen().0.is_empty());
}

#[test]
fn cin_2_1_the_sheet_does_not_go_if_something_did_not_arrive() {
    for lies in 0..EVERYTHING {
        let refused = sent(&FILES, Wrong::Lies(lies)).0.unwrap_err();
        assert!(
            !seen().0.iter().any(|file| file == SHEET),
            "{lies}: {refused}"
        );
        if let Some(file) = lies.checked_sub(1).map(|at| FILES[at]) {
            assert!(
                refused.contains(&format!("{file}: it did not arrive")),
                "{refused}"
            );
        }
        anew();
    }
}

#[test]
fn cin_2_1_a_folder_that_is_not_that_of_its_checksums_is_not_sent() {
    for missing in FILES {
        let files: Vec<&str> = FILES.into_iter().filter(|file| *file != missing).collect();
        assert!(sent(&files, Wrong::Nothing).0.is_err(), "{missing}");
        assert!(seen().0.is_empty() && !seen().1.iter().any(|one| one.contains(" copy ")));
    }
    let more = [&FILES[..], &["other.zip"]].concat();
    let refused = sent(&more, Wrong::Nothing).0.unwrap_err();
    assert!(
        refused.starts_with("other.zip: ") && seen().0.is_empty(),
        "{refused}"
    );
}

#[test]
fn cin_2_2_a_release_that_has_files_receives_nothing() {
    OUTSIDE.with_borrow_mut(|outside| outside.files.push(("other.zip".to_owned(), true)));
    let (ended, said) = sent(&FILES, Wrong::Nothing);
    assert!(ended.unwrap()[0].contains("other.zip"));
    assert_eq!((said.as_str(), seen().0.len()), ("", 1));
}
