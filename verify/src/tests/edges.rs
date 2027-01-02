//! What the second review found at the edges: copies of a seal, what the system refuses, links, and files made on purpose.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::objects::{CHAIN, faults, history, one};
use super::shared::{Case, Cases, Folder};
use crate::canonical;

/// Writes a file of the outside place with something changed, perhaps with another name.
fn copy(case: &Case, from: &str, to: &str, change: impl FnOnce(&mut Value)) {
    let mut document: Value = serde_json::from_slice(&case.outside.1.read(from)).unwrap();
    change(&mut document);
    case.outside.1.write(to, &canonical::write(&document));
}

const THIRD: &str = "000000000003-r1.json";

fn with_false_signature(document: &mut Value) {
    document["seal"]["body"]["signatures"][0]["value"] = json!("A".repeat(86));
}

#[test]
fn fmt_4_11_each_copy_of_a_seal_is_believed_by_its_own_signature() {
    for (good, bad) in [("zz", "r1"), ("r1", "aa")] {
        for name in ["history", "only what is outside"] {
            let case = Cases::named(name);
            let path = |replica: &str| format!("000000000003-{replica}.json");
            let original = case.outside.1.read(THIRD);
            case.outside.1.write(&path(good), &original);
            if good != "r1" {
                copy(&case, THIRD, &path(good), |one| {
                    one["seal"]["replica"] = json!(good)
                });
            }
            copy(&case, THIRD, &path(bad), |one| {
                one["seal"]["replica"] = json!(bad);
                with_false_signature(one);
            });
            let found = faults(&case);
            let of_bad = ("key", format!("outside/{}", path(bad)));
            assert!(found.contains(&of_bad), "{name}: {found:?}");
            // With the storage, another replica is not the one that wrote it there.
            let others = found.iter().filter(|one| **one != of_bad);
            assert!(name == "history" || others.count() == 0, "{found:?}");
        }
    }
}

#[test]
fn fmt_4_11_a_false_signature_in_the_storage_is_not_a_fault_of_the_key_outside() {
    let case = history();
    let path = "streams/seals/_/000000000005";
    let mut all = super::objects::events(&case.storage.1, path);
    all[0]["body"]["signatures"][0]["value"] = json!("A".repeat(86));
    super::objects::write(&case.storage.1, path, &all);
    let found = faults(&case);
    assert_eq!(found[0], ("key", path.to_owned()));
    assert!(
        found[1..].iter().all(|(form, _)| *form != "key"),
        "{found:?}"
    );
}

#[test]
fn fmt_4_11_a_change_of_key_that_cannot_be_tried_accuses_nobody() {
    use crate::fault::Said;
    use crate::record::Seal;
    use crate::seals::Seals;
    use crate::verification::said_by;
    let schemas = crate::schema::Schemas::read().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let example = root.join("contracts/examples/nucifraga.seal-1/valid/key-changed.json");
    let mut example: Value = serde_json::from_slice(&fs::read(example).unwrap()).unwrap();
    for wanted in [Said::KeyUnknown, Said::KeyReplaced] {
        let seal = std::rc::Rc::new(Seal::read(&example, &schemas).unwrap());
        let seals = Seals::new(
            [std::rc::Rc::clone(&seal)].into_iter(),
            std::slice::from_ref(&seal.kid),
        );
        let notes = said_by(&seal, &seals);
        assert_eq!(notes[0].said, wanted);
        // And without any signature of the old key, it did not sign.
        example["signatures"].as_array_mut().unwrap().truncate(1);
    }
}

#[test]
fn fmt_4_5_a_file_outside_says_each_thing_once_and_nothing_that_its_seal_denies() {
    let changes: [fn(&mut Value); 5] = [
        |one| {
            let mut line = one["lines"][0].clone();
            line["n"] = json!(99999);
            one["lines"].as_array_mut().unwrap().insert(0, line);
        },
        |one| {
            let line = one["lines"][0].clone();
            one["lines"].as_array_mut().unwrap().push(line);
        },
        |one| {
            let mut line = one["lines"][0].clone();
            line["why"] = json!("expired");
            line["id"] = json!("never");
            one["left"] = json!([line.clone(), line]);
        },
        |one| {
            let mut event = one["seal"].clone();
            event["kind"] = json!("authority");
            one["authority"] = json!([event]);
        },
        |one| {
            let mut event = one["seal"].clone();
            event["kind"] = json!("removals");
            one["removals"] = json!([event]);
        },
    ];
    for name in ["history", "only what is outside"] {
        for (at, change) in changes.iter().enumerate() {
            let case = Cases::named(name);
            let path = "000000000005-r2.json";
            copy(&case, path, path, change);
            assert_eq!(
                faults(&case),
                one("altered", &format!("outside/{path}")),
                "{at}"
            );
        }
    }
}

#[test]
fn fmt_3_4_only_a_file_says_that_a_chain_is_being_deleted() {
    let unsealed = "Records too new to have a seal yet: 2.";
    let case = Cases::named("the same, without looking outside");
    let notes = case.report().notes();
    assert!(notes.contains(&unsealed.to_owned()), "{notes:?}");
    fs::create_dir(case.storage.1.path.join("streams/audit/c1/gone")).unwrap();
    assert_eq!(case.report().notes(), notes);
}

#[test]
fn sto_4_13_what_is_no_folder_in_the_place_of_a_chain_is_damage() {
    let case = history();
    case.storage.1.write("streams/audit/r9", b"a file");
    assert_eq!(faults(&case), one("altered", "streams/audit/r9"));
}

#[cfg(unix)]
#[test]
fn sto_1_4_no_link_to_a_folder_is_followed_inside_the_storage() {
    for (link, wanted) in [
        ("streams/audit/r1", CHAIN),
        ("streams/audit", "streams/audit"),
        ("streams/seals/_", "streams/seals/_"),
        ("streams/seals", "streams/seals/_"),
    ] {
        let case = history();
        let apart = Folder::new();
        let (place, moved) = (case.storage.1.path.join(link), apart.path.join("moved"));
        fs::rename(&place, &moved).unwrap();
        std::os::unix::fs::symlink(&moved, &place).unwrap();
        let found = faults(&case);
        assert!(
            found.contains(&("altered", wanted.to_owned())),
            "{link}: {found:?}"
        );
    }
    let case = history();
    let apart = Folder::new();
    let (place, moved) = (case.storage.1.path.join("blobs"), apart.path.join("moved"));
    fs::rename(&place, &moved).unwrap();
    std::os::unix::fs::symlink(&moved, &place).unwrap();
    let found = faults(&case);
    assert!(
        found[0].0 == "altered" && found[0].1.starts_with("blobs/seals/_/"),
        "{found:?}"
    );
    // The folder that is given may be a link: it is the person who gives it.
    let case = history();
    let link = apart.path.join("link");
    std::os::unix::fs::symlink(&case.storage.1.path, &link).unwrap();
    let arguments = [
        "--key".into(),
        case.keys[0].clone().into(),
        "--storage".into(),
        link.into(),
    ];
    assert_eq!(crate::program::answer(&arguments, None).unwrap().exit, 0);
}

/// Whoever runs the tests as the administrator of the system can read everything, so there the system refuses nothing.
#[cfg(unix)]
#[test]
fn sto_4_13_what_the_system_refuses_is_no_damage_and_nothing_else_is_said() {
    use std::os::unix::fs::PermissionsExt;
    let set = |path: &Path, mode: u32| {
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap()
    };
    for (of_storage, path, said) in [
        (
            true,
            "streams/audit/r1/000000000003",
            "streams/audit/r1/000000000003",
        ),
        (true, "streams/audit/r1", "streams/audit/r1"),
        (true, "streams/seals/_", "streams/seals/_"),
        (true, "blobs/seals", "blobs/seals/_/"),
        (true, "format", "format"),
        (true, "installation", "installation"),
        (
            false,
            "000000000003-r1.json",
            "outside/000000000003-r1.json",
        ),
        (false, "installation", "outside/installation"),
    ] {
        let case = history();
        // Another fault, which is not said either: nobody knows what there is.
        case.storage.1.damage("streams/audit/c1/000000000001", 9);
        let folder = if of_storage {
            &case.storage.1
        } else {
            &case.outside.1
        };
        let place = folder.path.join(path);
        let was = fs::metadata(&place).unwrap().permissions().mode();
        set(&place, 0);
        if fs::read(&place).is_ok() || fs::read_dir(&place).is_ok() {
            set(&place, was);
            return;
        }
        let report = case.report();
        set(&place, was);
        let found = report.findings();
        assert_eq!((found.len(), report.exit()), (1, 4), "{path}: {found:?}");
        assert!(
            found[0].0 == "NUC_STO_UNAVAILABLE" && found[0].1.starts_with(said),
            "{found:?}"
        );
        assert!(report.notes().is_empty());
    }
}

/// A file of the system that is there and that nobody can read, not even its administrator.
#[cfg(target_os = "linux")]
#[test]
fn sto_4_13_a_part_of_the_disk_that_fails_is_told_with_its_path() {
    let read = crate::disk::file(Path::new("/proc/self"), Path::new("mem"));
    assert!(read.is_err_and(|refused| refused.0 == "mem"));
}
