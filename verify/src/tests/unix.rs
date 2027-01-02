//! Links and permissions, as Linux and macOS have them.

use std::fs;
use std::path::Path;

use super::objects::{CHAIN, faults, history, one};
use super::shared::Folder;

#[test]
fn sto_1_4_no_link_is_followed_inside_the_storage() {
    let case = history();
    let path = case.storage.1.path.join(CHAIN).join("000000000003");
    let other = case.storage.1.path.join("moved");
    std::fs::rename(&path, &other).unwrap();
    std::os::unix::fs::symlink(&other, &path).unwrap();
    assert_eq!(
        faults(&case),
        one("altered", &format!("{CHAIN}/000000000003"))
    );
}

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
