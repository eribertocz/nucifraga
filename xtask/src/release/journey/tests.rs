use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::travel;
use crate::process;
use crate::release::random;
use crate::release::sheet::fixed;
use crate::tests::invented::this_repository;

/// What the program is built from.
const PLACES: [&str; 6] = [
    "crates/",
    "contracts/",
    "verify/",
    "xtask/",
    "Cargo.",
    "rust-toolchain.toml",
];

/// Builds the program of a folder, in `target`, and gives where it is.
fn built(source: &Path, target: &Path) -> PathBuf {
    let mut cargo = process::cargo(source);
    cargo
        .args(["build", "--quiet", "--package", "nucifraga", "--target-dir"])
        .arg(target);
    process::read(&mut cargo).unwrap();
    let name = format!("nucifraga{}", std::env::consts::EXE_SUFFIX);
    target.join("debug").join(name)
}

/// The code of this repository as if it were already 0.1.1. A file that did not change is not written, so that it is not
/// built again.
fn next_version(place: &Path) {
    let repository = this_repository();
    for path in repository.files().unwrap() {
        if !PLACES.iter().any(|one| path.starts_with(one)) {
            continue;
        }
        let mut content = fs::read(repository.root().join(&path)).unwrap();
        if ["Cargo.toml", "Cargo.lock"].contains(&path.as_str()) {
            let text = String::from_utf8(content).unwrap();
            // The lock has also libraries of others with that version, whose line is not after the name of one of ours.
            let mut ours = path == "Cargo.toml";
            let lines = text.lines().map(|line| {
                if let Some(name) = line.strip_prefix("name = \"") {
                    ours = name.starts_with("nucifraga") || name.starts_with("xtask");
                }
                if ours && line == "version = \"0.1.0\"" {
                    "version = \"0.1.1\"\n".to_owned()
                } else {
                    format!("{line}\n")
                }
            });
            content = lines.collect::<String>().into_bytes();
        }
        let to = place.join(&path);
        if fs::read(&to).ok().as_ref() != Some(&content) {
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::write(&to, content).unwrap();
        }
    }
}

#[test]
fn del_3_2_a_version_goes_to_the_next_one_and_back_with_its_backup() {
    let repository = this_repository();
    let target = repository.root().join("target");
    let place = target.join("next-version");
    next_version(&place.join("source"));
    let from = built(repository.root(), &target);
    let next = built(&place.join("source"), &place.join("target"));
    let said = process::read(Command::new(&next).arg("version")).unwrap();
    assert_eq!(said.trim(), "nucifraga 0.1.1");

    let folder = place.join("installation");
    let sheet = fixed(&repository).unwrap();
    travel(&folder, sheet.clone(), &from, &next).unwrap();

    // The door of the same program, for a moment (THR-4.5).
    let place = place.join("random");
    let moment = std::time::Duration::from_millis(500);
    assert!(random::send(&place, sheet.clone(), &from, moment, 7).unwrap() > 0);

    // A sheet that says a command or a key that the program does not have is noticed.
    let mut other = sheet.clone();
    other["commands"]["restore"][2] = "--anew".into();
    let refused = travel(&folder, other, &from, &next).unwrap_err();
    assert!(refused.to_string().starts_with("restore: "), "{refused}");
    // A restore that ends well and restores nothing is noticed too.
    let mut other = sheet.clone();
    other["commands"]["restore"] = other["commands"]["version"].clone();
    let refused = travel(&folder, other, &from, &next).unwrap_err();
    assert!(
        refused.to_string().contains("not as in the backup"),
        "{refused}"
    );
    let mut other = sheet;
    other["configuration"]["bindings"]["language"] = "tongue".into();
    let refused = travel(&folder, other, &from, &next).unwrap_err();
    assert!(refused.to_string().contains("tongue"), "{refused}");
}
