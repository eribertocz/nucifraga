//! The folders that are given: the files that say what they are, a backup, links, and that nothing is written in them.

use super::objects::{CHAIN, faults, history, one, proved};
use super::shared::{Cases, Folder};

#[test]
fn fmt_3_6_a_damaged_format_or_installation_ends_it_and_nothing_more_is_looked_at() {
    for (path, content) in [
        ("format", Some("nucifraga 2")),
        ("format", Some("nucifraga 02\n")),
        ("format", Some("nucifraga \n")),
        ("format", None),
        (
            "installation",
            Some("3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d\n"),
        ),
        ("installation", None),
    ] {
        let case = history();
        case.storage.1.delete(&format!("{CHAIN}/000000000003"));
        match content {
            Some(content) => case.storage.1.write(path, content.as_bytes()),
            None => case.storage.1.delete(path),
        }
        let report = case.report();
        assert_eq!(report.faults(), one("damaged", path));
        assert_eq!(report.exit(), 5);
        assert_eq!(report.notes(), ["Alterations or gaps found: 1."]);
    }
}

#[test]
fn fmt_3_6_a_storage_of_a_newer_version_is_not_looked_at() {
    for number in ["3", "99999999999999999999999"] {
        let case = history();
        case.storage
            .1
            .write("format", format!("nucifraga {number}\n").as_bytes());
        case.storage.1.delete("installation");
        let report = case.report();
        assert_eq!((report.faults(), report.exit()), (one("newer", ""), 4));
    }
    let case = history();
    case.storage.1.write("format", b"nucifraga 1\n");
    assert_eq!(case.report().exit(), 0);
}

#[test]
fn fmt_4_9_an_outside_place_of_another_installation_or_without_its_file_is_never_good() {
    let path = one("damaged", "outside/installation");
    let case = history();
    case.outside.1.delete("installation");
    assert_eq!(faults(&case), path);
    let other = proved(b"00000000-7d1e-4b6a-9c35-0e2f4a6b8c1d\n");
    case.outside.1.write("installation", &other);
    assert_eq!(faults(&case), path);
    case.outside.1.damage("installation", 1);
    assert_eq!(faults(&case), path);
    // Alone, each seal says that it is of another.
    let case = Cases::named("only what is outside");
    case.outside.1.write("installation", &other);
    let found = faults(&case);
    assert_eq!(
        found[0],
        ("altered", "outside/000000000001-r1.json".to_owned())
    );
}

#[test]
fn aud_2_5_a_folder_of_a_backup_serves_as_a_storage() {
    let case = history();
    let before = case.report();
    case.storage.1.write("backup.json", b"{}");
    case.storage.1.write("backup.sha256", b"0");
    assert_eq!(case.report().0, before.0);
}

#[cfg(unix)]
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
fn thr_7_6_it_writes_nothing_and_a_folder_without_permission_of_writing_serves() {
    let case = history();
    let folders = [&case.storage.1, &case.outside.1];
    let before = folders.map(Folder::everything);
    let report = case.report();
    for folder in folders {
        set_writable(folder, false);
    }
    let again = case.report();
    for folder in folders {
        set_writable(folder, true);
    }
    assert_eq!((report.exit(), report.0), (0, again.0));
    assert!(before == folders.map(Folder::everything));
}

/// Of every file and, where the system keeps it, of every folder.
fn set_writable(folder: &Folder, writable: bool) {
    let files = folder.everything();
    let places: std::collections::BTreeSet<_> = files
        .keys()
        .flat_map(|file| {
            file.ancestors()
                .take_while(|one| one.starts_with(&folder.path))
        })
        .collect();
    for place in places {
        let mut permissions = std::fs::metadata(place).unwrap().permissions();
        make_writable(&mut permissions, writable);
        std::fs::set_permissions(place, permissions).unwrap();
    }
}

#[cfg(unix)]
fn make_writable(permissions: &mut std::fs::Permissions, writable: bool) {
    use std::os::unix::fs::PermissionsExt;
    let mode = permissions.mode();
    permissions.set_mode(if writable {
        mode | 0o200
    } else {
        mode & !0o222
    });
}

#[cfg(not(unix))]
fn make_writable(permissions: &mut std::fs::Permissions, writable: bool) {
    permissions.set_readonly(!writable);
}
