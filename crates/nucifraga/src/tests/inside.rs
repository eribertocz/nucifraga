//! No place inside another (STO-4.14).

use std::ffi::OsString;
use std::fs;

use super::folder::{Folder, REQUIRED, faults, with};
use super::installation_key::storage;
use crate::inside::are_together;
use crate::texts::Language;

/// Every path of the folder, in order.
fn all(folder: &Folder) -> Vec<String> {
    let mut found = Vec::new();
    let mut folders = vec![folder.path("")];
    while let Some(one) = folders.pop() {
        for entry in fs::read_dir(one).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() && !path.is_symlink() {
                folders.push(path.clone());
            }
            found.push(path.to_str().unwrap().to_owned());
        }
    }
    found.sort();
    found
}

/// A storage with a backup in `copy`, and a link to each one.
fn linked() -> Folder {
    let folder = storage();
    folder.configured(&with(
        "audit",
        "outside_copy = { path = \"/mnt/outside/nucifraga\" }",
    ));
    assert_eq!(run(&folder, &["backup", "@copy"]), (0, String::new()));
    for name in ["data", "copy", "outside"] {
        fs::create_dir_all(folder.path(name)).unwrap();
        link(&folder, name);
    }
    folder
}

#[cfg(unix)]
fn link(folder: &Folder, name: &str) {
    std::os::unix::fs::symlink(folder.path(name), folder.path(&format!("to-{name}"))).unwrap();
}

/// Windows lets only an administrator make a link of another kind.
#[cfg(windows)]
fn link(folder: &Folder, name: &str) {
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([folder.path(&format!("to-{name}")), folder.path(name)])
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
}

/// Its code of exit, and the first line if it did not go well.
fn run(folder: &Folder, words: &[&str]) -> (u8, String) {
    let whole = |word: &&str| match word.strip_prefix('@') {
        Some(name) => folder.path(name).into_os_string(),
        None => OsString::from(word),
    };
    let mut arguments: Vec<OsString> = words.iter().map(whole).collect();
    arguments.extend([
        "--config".into(),
        folder.path("nucifraga.toml").into_os_string(),
    ]);
    let ended = crate::run(&arguments, Language::English).unwrap();
    let first = ended.said.lines().next().unwrap_or_default().to_owned();
    (
        ended.exit,
        if ended.exit == 0 {
            String::new()
        } else {
            first
        },
    )
}

#[test]
fn sto_4_14_a_place_inside_another_is_refused_and_nothing_is_written() {
    let folder = linked();
    folder.write("new.key", &"a1".repeat(32));
    fs::copy(folder.path("new.key"), folder.path("outside/new.key")).unwrap();
    let before = all(&folder);
    for (words, wrong) in [
        (&["backup", "@data/copy"][..], "data/copy"),
        (&["backup", "@data"], "data"),
        (&["backup", "@to-data/copy"], "to-data/copy"),
        (
            &["backup", "@to-data/not/there/copy"],
            "to-data/not/there/copy",
        ),
        (&["backup", "@outside/copy"], "outside/copy"),
        (&["backup", "@to-outside/copy"], "to-outside/copy"),
        // It holds them all, and the keys.
        (&["backup", "@"], ""),
        (&["restore", "@data"], "data"),
        (&["restore", "@to-data"], "to-data"),
        (&["restore", "@data/streams", "--again"], "data/streams"),
        (&["restore", "@copy", "--to", "@copy/new"], "copy/new"),
        (&["restore", "@copy", "--to", "@to-copy/new"], "to-copy/new"),
        (&["restore", "@copy", "--to", "@copy"], "copy"),
        (&["restore", "@copy/streams", "--to", "@copy"], "copy"),
        (&["restore", "@copy", "--to", "@data/new"], "data/new"),
        (&["restore", "@copy", "--to", "@to-data"], "to-data"),
        (&["keys", "change", "@outside/new.key"], "outside/new.key"),
        (
            &["keys", "change", "@to-outside/new.key"],
            "to-outside/new.key",
        ),
    ] {
        let (exit, said) = run(&folder, words);
        let path = crate::texts::shortened(&folder.path(wrong).to_string_lossy());
        assert_eq!(exit, 2, "{words:?}: {said}");
        let start = format!(
            "NUC_DEL_COMMAND {path} is inside a folder that Nucifraga uses, or holds one. Nothing was written or deleted."
        );
        assert!(said.starts_with(&start), "{words:?}: {said}");
        assert_eq!(all(&folder), before, "{words:?}");
    }
    // Beside the old one there is nothing wrong.
    assert_eq!(
        run(&folder, &["keys", "change", "@new.key"]),
        (0, String::new())
    );
}

/// A folder where there is only a key of the configuration: a restore would delete it, and a backup would be beside it.
#[test]
fn sto_4_14_a_place_that_holds_a_key_is_refused() {
    let folder = linked();
    fs::create_dir(folder.path("secret")).unwrap();
    fs::copy(folder.path("audit.key"), folder.path("secret/audit.key")).unwrap();
    folder.configured(&REQUIRED.replace(
        "/etc/nucifraga/audit.key",
        "/etc/nucifraga/secret/audit.key",
    ));
    let before = all(&folder);
    for words in [
        &["backup", "@secret"][..],
        &["restore", "@secret"],
        &["restore", "@copy", "--to", "@secret"],
    ] {
        let (exit, said) = run(&folder, words);
        assert_eq!(exit, 2, "{words:?}: {said}");
        assert!(said.contains(" is inside a folder that Nucifraga uses, or holds one."));
        assert_eq!(all(&folder), before, "{words:?}");
    }
}

/// Two keys may be the same file, and then there is nothing to change.
#[test]
fn fmt_5_4_the_key_that_is_in_use_changes_nothing() {
    let folder = linked();
    for path in ["@storage.key", "@audit.key"] {
        fs::copy(folder.path("storage.key"), folder.path("audit.key")).unwrap();
        let ended = run(&folder, &["keys", "change", path]);
        assert_eq!(ended, (0, String::new()), "{path}");
    }
}

#[test]
fn sto_4_14_the_places_of_a_configuration_are_apart() {
    let folder = linked();
    let inside = "One cannot be inside the other: use folders apart.";
    let refused = |one: &str, other: &str| format!("{one} and {other} do not agree. {inside}");
    fs::copy(folder.path("audit.key"), folder.path("data/audit.key")).unwrap();
    fs::copy(folder.path("audit.key"), folder.path("outside/audit.key")).unwrap();
    let outside = |path: &str| with("audit", &format!("outside_copy = {{ path = \"{path}\" }}"));
    for (configuration, expected) in [
        (REQUIRED.to_owned(), vec![]),
        (outside("/mnt/outside/nucifraga"), vec![]),
        (outside("/var/lib/nucifraga-outside"), vec![]),
        (
            outside("/var/lib/nucifraga"),
            vec![refused("audit.outside_copy.path", "storage.path")],
        ),
        (
            outside("/var/lib/nucifraga/outside"),
            vec![refused("audit.outside_copy.path", "storage.path")],
        ),
        (
            outside("/etc/nucifraga/to-data/outside"),
            vec![refused("audit.outside_copy.path", "storage.path")],
        ),
        (
            REQUIRED.replace("/etc/nucifraga/audit.key", "/var/lib/nucifraga/audit.key"),
            vec![refused("audit.signing_key", "storage.path")],
        ),
        (
            REQUIRED.replace(
                "/etc/nucifraga/audit.key",
                "/etc/nucifraga/to-data/audit.key",
            ),
            vec![refused("audit.signing_key", "storage.path")],
        ),
        (
            REQUIRED.replace("/etc/nucifraga/storage.key", "/var/lib/nucifraga/audit.key"),
            vec![refused("storage.key", "storage.path")],
        ),
        (
            outside("/mnt/outside/nucifraga").replace(
                "/etc/nucifraga/audit.key",
                "/mnt/outside/nucifraga/audit.key",
            ),
            vec![refused("audit.signing_key", "audit.outside_copy.path")],
        ),
        (
            with(
                "audit",
                "previous_signing_key = { file = \"/var/lib/nucifraga/audit.key\" }",
            ),
            vec![refused("audit.previous_signing_key", "storage.path")],
        ),
    ] {
        assert_eq!(faults(&folder, &configuration), expected, "{configuration}");
    }
}

/// What exists and what does not, as it is written and as the system finds it.
#[test]
fn sto_4_14_what_only_begins_with_the_same_letters_is_apart() {
    let folder = linked();
    let together = |one: &str, other: &str| are_together(&folder.path(one), &folder.path(other));
    assert!(!together("data", "data-2") && !together("data-2", "data"));
    assert!(!together("not/a", "not/ab") && together("not/a", "not/a/b"));
    assert!(together("data/../data/a", "data") && !together("data/../new", "data"));
    assert!(together("to-data", "data") && together("data", "to-data/a/b"));
    assert!(!together("to-data", "to-copy"));
    // A link that is inside goes with the folder, wherever it leads.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(folder.path("copy"), folder.path("data/link")).unwrap();
        assert!(together("data/link", "data") && together("data/link", "copy/a"));
    }
}
