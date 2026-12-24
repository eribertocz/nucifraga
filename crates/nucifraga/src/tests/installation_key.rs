//! `keys new` and `keys change`, as whoever writes them sees them (FMT-5.4, FMT-5.5, FMT-5.7).

use std::ffi::OsString;
use std::path::Path;

use nucifraga_contracts::types::report_1::Report;
use nucifraga_contracts::{Identifier, Shape, UtcInstant};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_store::{
    Directory, InstallationKey, OpenFailure, Outside, ReserveSize, Settings, SystemDisk,
    SystemRandomness,
};

use super::folder::{Folder, REQUIRED, with};
use crate::Ended;
use crate::texts::Language;

/// Runs a command whose arguments may be paths.
fn run<const COUNT: usize>(arguments: [&Path; COUNT]) -> Ended {
    let arguments = arguments.map(|argument| OsString::from(argument.as_os_str()));
    crate::run(&arguments, Language::English).unwrap()
}

fn change(folder: &Folder, configuration: &str, file: &str) -> Ended {
    let configuration = folder.configured(configuration);
    let words = ["keys", "change", "--config"].map(Path::new);
    let [keys, change, config] = words;
    run([keys, change, &folder.path(file), config, &configuration])
}

/// The storage of the configurations of the tests, opened with the key of a file.
fn open(folder: &Folder, key: &str) -> Result<Directory, OpenFailure> {
    let file = std::fs::read(folder.path(key)).unwrap();
    let settings = Settings {
        path: folder.path("data"),
        replica: Identifier::ours("r1").unwrap(),
        key: InstallationKey::of_file(&file).unwrap(),
        reserve: ReserveSize {
            bytes: 0,
            files: 0,
            last_files: 0,
            last_bytes: 0,
        },
    };
    let now = UtcInstant::ours("2026-12-23T10:00:00.000Z").unwrap();
    let outside = Outside {
        disk: Box::new(SystemDisk),
        clock: Box::new(FixedClock::at(now)),
        randomness: Box::new(SystemRandomness),
    };
    Directory::open(settings, outside).map(|opened| opened.directory)
}

/// A folder with a storage that opens with `storage.key`, and another key in `new.key`.
fn storage() -> Folder {
    let folder = Folder::new();
    folder.write("new.key", &"a1".repeat(32));
    drop(open(&folder, "storage.key").unwrap());
    folder
}

const CHANGED: &str = "The data opens now with the new key. Before starting, write in the configuration, in storage.key, the path of the new file.
Do not delete or replace the old file: the backups made with it need it.
";

#[test]
fn fmt_5_5_keys_new_says_where_the_two_keys_are_and_the_configuration_admits_them() {
    let folder = Folder::new();
    let place = folder.path("keys");
    let new = || run([Path::new("keys"), Path::new("new"), &place]);
    let made = new();
    assert_eq!(made.exit, 0);
    let mut expected = "Two keys were made: ".to_owned();
    assert!(made.said.starts_with(&expected), "{}", made.said);
    expected = "\nKeep a copy of storage.key away from this computer and from the backups. Without it nobody can open the data, not even with a backup.\n".to_owned();
    if cfg!(windows) {
        expected.push_str("They took the permissions of their folder. Check that only the account of Nucifraga can open it.\n");
    }
    assert!(made.said.ends_with(&expected), "{}", made.said);
    let configuration = REQUIRED
        .replace(
            "/etc/nucifraga/storage.key",
            "/etc/nucifraga/keys/storage.key",
        )
        .replace("/etc/nucifraga/audit.key", "/etc/nucifraga/keys/audit.key");
    let (exit, said) = folder.check(&configuration);
    assert_eq!(exit, 0, "{said:?}");
    assert!(
        !said
            .iter()
            .any(|line| line.contains("Others on this computer"))
    );
    // No answer holds them.
    let key = std::fs::read_to_string(place.join("storage.key")).unwrap();
    assert!(!made.said.contains(key.trim()));
    let again = new();
    assert_eq!(again.exit, 1);
    assert!(
        again
            .said
            .starts_with("NUC_STO_NOT_EMPTY There are already keys in ")
    );
    assert_eq!(
        std::fs::read_to_string(place.join("storage.key")).unwrap(),
        key
    );
}

#[test]
fn fmt_5_5_keys_new_without_the_folder_above_says_so() {
    let folder = Folder::new();
    let place = folder.path("not/there");
    let ended = run([Path::new("keys"), Path::new("new"), &place]);
    assert_eq!(ended.exit, 4);
    let said = "NUC_STO_UNAVAILABLE The folder ";
    assert!(ended.said.starts_with(said) && ended.said.contains(" cannot be read or written."));
}

#[test]
fn fmt_5_4_keys_change_changes_the_key_and_says_what_to_do() {
    let folder = storage();
    let ended = change(&folder, REQUIRED, "new.key");
    assert_eq!((ended.exit, ended.said.as_str()), (0, CHANGED));
    assert_eq!(
        open(&folder, "storage.key").map(drop),
        Err(OpenFailure::Key)
    );
    assert!(open(&folder, "new.key").is_ok());
    // In the language of the configuration.
    let spanish = change(&folder, &with("", "language = \"es\""), "new.key");
    assert!(
        spanish
            .said
            .starts_with("Los datos se abren ahora con la clave nueva.")
    );
}

#[test]
fn fmt_5_7_a_file_that_is_not_a_key_is_refused_and_changes_nothing() {
    let folder = storage();
    for (content, name) in [
        (Some(""), "wrong.key"),
        (Some("a letter"), "wrong.key"),
        (None, "nothing.key"),
    ] {
        if let Some(content) = content {
            folder.write(name, content);
        }
        let ended = change(&folder, REQUIRED, name);
        assert_eq!(ended.exit, 2);
        assert!(ended.said.starts_with("NUC_DEL_COMMAND "), "{}", ended.said);
        let next = "Check the path. It should be this: A file made by nucifraga keys new.\n";
        assert!(ended.said.ends_with(next), "{}", ended.said);
        // That of `storage.key`, too.
        let configuration = REQUIRED.replace(
            "/etc/nucifraga/storage.key",
            &format!("/etc/nucifraga/{name}"),
        );
        let ended = change(&folder, &configuration, "new.key");
        assert_eq!(ended.exit, 3);
        let said = "NUC_DEL_CONFIGURATION The file of storage.key cannot be read, or does not have";
        assert!(ended.said.starts_with(said), "{}", ended.said);
    }
    assert!(open(&folder, "storage.key").is_ok());
}

/// The first words of what is said, of what it speaks, and its code of exit.
type Expected = (&'static str, &'static str, u8);

/// Changes something of the storage before the order.
type Harm = fn(&Folder);

#[test]
fn fmt_5_4_each_reason_why_the_key_does_not_change_has_its_text() {
    let cases: [(Harm, Expected); 9] = [
        (
            |folder| folder.write("storage.key", &"3c".repeat(32)),
            (
                "NUC_STO_KEY The key of storage.key does not open the data.",
                "storage.key",
                3,
            ),
        ),
        (
            |folder| {
                folder.write("storage.key", &"3c".repeat(32));
                let mark = mark(0xa1);
                folder.write("data/changing", &mark);
            },
            (
                "NUC_STO_KEY Some of the data opens with the old key",
                "storage.key",
                3,
            ),
        ),
        (
            |folder| {
                folder.write("storage.key", &"3c".repeat(32));
                folder.write("data/changing", "of another");
            },
            (
                "NUC_STO_KEY Another change of key was left half done",
                "storage.key",
                3,
            ),
        ),
        (
            |folder| folder.write("data/keys/_/names", "half"),
            (
                "NUC_STO_DAMAGED This is damaged or missing: keys/_/names.",
                "keys/_/names",
                5,
            ),
        ),
        (
            |folder| {
                std::fs::create_dir(folder.path("data/keys/ana")).unwrap();
                folder.write("data/keys/ana/c1", "half");
                folder.write("data/keys/ana/c2", "half");
            },
            (
                "NUC_STO_DAMAGED A key is damaged: keys/ana/c1.",
                "keys/ana/c1",
                5,
            ),
        ),
        (
            |folder| std::fs::remove_file(folder.path("data/format")).unwrap(),
            (
                "NUC_STO_DAMAGED The storage folder holds something",
                "format",
                5,
            ),
        ),
        (
            |folder| folder.write("data/format", "nucifraga 2\n"),
            (
                "NUC_DEL_STATE_NEWER The data was written by a newer version",
                "",
                4,
            ),
        ),
        (
            |folder| {
                std::fs::remove_file(folder.path("data/lock")).unwrap();
                std::fs::create_dir(folder.path("data/lock")).unwrap();
            },
            (
                "NUC_STO_DAMAGED This is damaged or missing: lock.",
                "lock",
                5,
            ),
        ),
        (
            |folder| {
                std::fs::remove_file(folder.path("nucifraga.toml")).unwrap_or_default();
                std::fs::remove_dir_all(folder.path("data")).unwrap();
            },
            (
                "NUC_STO_DAMAGED The storage folder holds something",
                "format",
                5,
            ),
        ),
    ];
    for (harm, (said, about, exit)) in cases {
        let folder = storage();
        harm(&folder);
        let ended = change(&folder, REQUIRED, "new.key");
        assert!(ended.said.starts_with(said), "{}", ended.said);
        assert_eq!(ended.exit, exit, "{said}");
        let report = report(&folder);
        assert_eq!(report.command.as_str(), "keys change");
        assert_eq!(report.findings.items()[0].about.as_str(), about);
    }
}

/// What `changing` holds during a change to the key with these bytes.
fn mark(byte: u8) -> String {
    format!(
        "{}\n",
        nucifraga_contracts::Hash::of_bytes(&[byte; 32]).as_str()
    )
}

fn report(folder: &Folder) -> Report {
    let configuration = folder.path("nucifraga.toml");
    let [keys, change, config, json] = ["keys", "change", "--config", "--json"].map(Path::new);
    let ended = run([
        keys,
        change,
        json,
        &folder.path("new.key"),
        config,
        &configuration,
    ]);
    Report::read(ended.said.as_bytes()).unwrap()
}

#[test]
fn fmt_5_4_a_storage_in_use_is_told_and_with_damage_leaves_what_is_damaged() {
    let folder = storage();
    let used = open(&folder, "storage.key").unwrap();
    let ended = change(&folder, REQUIRED, "new.key");
    assert_eq!(ended.exit, 4);
    let said = "NUC_STO_LOCKED Another Nucifraga is using the same data.";
    assert!(ended.said.starts_with(said));
    drop(used);
    std::fs::create_dir(folder.path("data/keys/ana")).unwrap();
    folder.write("data/keys/ana/c1", "half");
    assert_eq!(change(&folder, REQUIRED, "new.key").exit, 5);
    let [keys, change, config, damage] =
        ["keys", "change", "--config", "--with-damage"].map(Path::new);
    let configuration = folder.path("nucifraga.toml");
    let ended = run([
        keys,
        change,
        &folder.path("new.key"),
        damage,
        config,
        &configuration,
    ]);
    assert_eq!((ended.exit, ended.said.as_str()), (0, CHANGED));
}

#[test]
fn txt_1_5_the_path_of_a_key_is_never_cut() {
    let folder = storage();
    let [owner, thing] = ["a".repeat(64), "b".repeat(64)];
    std::fs::create_dir(folder.path(&format!("data/keys/{owner}"))).unwrap();
    folder.write(&format!("data/keys/{owner}/{thing}"), "half");
    folder.configured(REQUIRED);
    let path = format!("keys/{owner}/{thing}");
    let report = report(&folder);
    let finding = &report.findings.items()[0];
    assert_eq!(finding.about.as_str(), path);
    assert!(finding.message.as_str().contains(&path));
}
