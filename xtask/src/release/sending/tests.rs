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
const SHEET: &str = "nucifraga-0.1.0-release.json";
/// In the order in which they are sent, after the image.
const FILES: [&str; 5] = [
    "nucifraga-0.1.0-linux-arm64.tar.gz",
    "nucifraga-0.1.0-sha256sums.txt",
    "nucifraga-0.1.0-windows-x86-64.zip",
    "nucifraga-0.1.0-release.json.sigstore.json",
    SHEET,
];

/// What the host and the registry have.
#[derive(Default)]
struct There {
    image: bool,
    files: Vec<String>,
    orders: Vec<String>,
}

thread_local! {
    static THERE: RefCell<There> = RefCell::default();
}

/// The host, asked for its releases.
fn releases(_address: &str) -> Result<String, crate::problem::Problem> {
    let files = THERE.with_borrow(|there| there.files.clone());
    let assets: Vec<String> = files
        .iter()
        .map(|name| format!("{{\"name\": \"{name}\"}}"))
        .collect();
    let assets = assets.join(", ");
    Ok(format!(
        "[{{\"tag_name\": \"v0.1.0\", \"prerelease\": true, \"assets\": [{assets}]}}]"
    ))
}

/// `gh` and `skopeo`, which do what they are told until there are so many things.
fn outside(command: &Command, most: usize) -> Ended {
    let mut words = vec![command.get_program().to_string_lossy().into_owned()];
    words.extend(
        command
            .get_args()
            .map(|word| word.to_string_lossy().into_owned()),
    );
    let line = words.join(" ");
    THERE.with_borrow_mut(|there| {
        let count = there.files.len().saturating_add(usize::from(there.image));
        let (success, errors) = if line.starts_with("skopeo inspect ") {
            (there.image, "manifest unknown")
        } else if count >= most {
            (false, "no answer")
        } else {
            let file = words.last().unwrap().rsplit(['/', '\\']).next().unwrap();
            if words[0] == "gh" {
                there.files.push(file.to_owned());
            } else {
                there.image = true;
            }
            (true, "")
        };
        there.orders.push(line);
        Ended {
            success,
            output: String::new(),
            errors: errors.to_owned(),
        }
    })
}

/// Sends an invented version while there is place for so many things: what has to be corrected, or how it was cut, and what
/// was written.
fn sent_until(most: usize) -> (Result<Vec<String>, String>, String) {
    let files = FILES.map(|file| (format!("release/{file}"), ""));
    let mut content = vec![("Cargo.toml", MANIFEST)];
    content.extend(files.iter().map(|(path, text)| (path.as_str(), *text)));
    let invented = Invented::new(&content);
    let root = invented.repository.root();
    let context = Context {
        ask: releases,
        ..context(Repository::new(root), Place::Ci)
    };
    let release = Release::read(&context.repository).unwrap();
    let mut screen = Vec::new();
    let mut run = |command: &mut Command| Ok(outside(command, most));
    let (folder, images) = (root.join("release"), root.join("images"));
    let ended = send(&context, &release, &folder, &images, &mut run, &mut screen);
    let ended = ended
        .map(|found| told(&found))
        .map_err(|problem| problem.to_string());
    (ended, String::from_utf8(screen).unwrap())
}

const EVERYTHING: usize = FILES.len() + 1;

fn there() -> There {
    THERE.take()
}

#[test]
fn cin_2_1_the_image_goes_first_and_the_sheet_last() {
    let (ended, said) = sent_until(EVERYTHING);
    assert_eq!(ended, Ok(Vec::new()));
    let there = there();
    assert!(there.image && there.files == FILES);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines[0], "sent: the image");
    assert!(
        lines[1..]
            .iter()
            .zip(FILES)
            .all(|(line, file)| *line == format!("sent: {file}"))
    );
    assert_eq!(lines.len(), EVERYTHING);
    // As they are, all the processors, and nothing is replaced.
    let copies = |line: &&String| line.starts_with("skopeo copy ");
    let copy = there.orders.iter().find(copies).unwrap();
    assert!(
        copy.starts_with("skopeo copy --all --preserve-digests oci:"),
        "{copy}"
    );
    assert!(
        copy.ends_with(":0.1.0 docker://ghcr.io/invented/invented:0.1.0"),
        "{copy}"
    );
    for order in there.orders.iter().filter(|line| line.starts_with("gh ")) {
        let begins = "gh release upload v0.1.0 --repo invented/invented ";
        let file = order.strip_prefix(begins).unwrap();
        assert!(!file.contains(' ') && !file.starts_with('-'), "{order}");
    }
}

#[test]
fn cin_2_1_a_version_that_was_cut_is_never_sent_again() {
    for cut in 0..EVERYTHING {
        let (ended, said) = sent_until(cut);
        let refused = ended.unwrap_err();
        // What arrived was written before the next one was tried.
        assert_eq!(said.lines().count(), cut, "{said}");
        assert!(refused.contains("number is not used again"), "{refused}");
        let asks = refused.contains("if it is, the version is complete");
        assert_eq!(asks, cut == FILES.len(), "{refused}");
        THERE.with_borrow_mut(|there| {
            assert!(!there.files.iter().any(|file| file == SHEET));
            there.orders.clear();
        });
        if cut > 0 {
            let (ended, said) = sent_until(EVERYTHING);
            let findings = ended.unwrap();
            assert!(
                findings.iter().any(|one| one.contains("CIN-2.2")),
                "{cut}: {findings:?}"
            );
            assert_eq!(said, "");
            let orders = there().orders;
            assert!(
                orders.iter().all(|one| one.starts_with("skopeo inspect ")),
                "{orders:?}"
            );
        }
    }
}

#[test]
fn cin_2_2_a_release_that_has_files_receives_nothing() {
    THERE.with_borrow_mut(|there| there.files.push("other.zip".to_owned()));
    let (ended, said) = sent_until(EVERYTHING);
    assert!(ended.unwrap()[0].contains("other.zip"));
    assert!(said.is_empty() && !there().image);
}

#[test]
fn cin_2_1_a_version_without_its_sheet_or_its_signature_is_not_sent() {
    for missing in [SHEET, FILES[3]] {
        let files = FILES.iter().filter(|file| **file != missing);
        let files = files.map(|file| (*file).to_owned()).collect();
        assert!(super::in_order(files, SHEET).is_err(), "{missing}");
    }
}
