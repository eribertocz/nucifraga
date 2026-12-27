//! `backup`, `verify-backup` and `restore`, as whoever writes them sees them (STO-4.1, STO-4.2, STO-4.10, OPS-1.1, OPS-1.3).

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

use nucifraga_contracts::types::report_1::Report;
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Identifier, List, Object, Shape, Whole, Word};
use nucifraga_ports::{
    Batch, EventNumber, Known, NewEvent, Owner, PersonalKey, Room, Store, StreamName,
};

use super::folder::{Folder, REQUIRED, with};
use super::installation_key::{open, storage};
use crate::Ended;
use crate::texts::Language;

/// Runs a command. What begins with `@` is in the folder.
fn run(folder: &Folder, words: &[&str]) -> Ended {
    let whole = |word: &&str| match word.strip_prefix('@') {
        Some(name) => folder.path(name).into_os_string(),
        None => OsString::from(word),
    };
    let arguments: Vec<OsString> = words.iter().map(whole).collect();
    crate::run(&arguments, Language::English).unwrap()
}

/// The same with the configuration that the folder has.
fn order(folder: &Folder, words: &[&str]) -> Ended {
    run(folder, &[words, &["--config", "@nucifraga.toml"]].concat())
}

/// The same again, with `--json`: the report says it as the sentences do.
fn report(folder: &Folder, words: &[&str]) -> Report {
    let ended = run(folder, &[words, &["--json"]].concat());
    let report = Report::read(ended.said.as_bytes()).unwrap();
    assert_eq!(report.exit_code.get(), i64::from(ended.exit));
    assert_eq!(report.command.as_str(), words[0]);
    report
}

/// What is said names what somebody wrote, and no other place of the computer.
fn path(folder: &Folder, name: &str) -> String {
    crate::texts::shortened(&folder.path(name).to_string_lossy())
}

/// A storage with some events of a person, a configuration and a key.
fn kept() -> Folder {
    let folder = storage();
    folder.configured(REQUIRED);
    write(&folder, 0);
    folder
}

fn write(folder: &Folder, after: i64) {
    let store = open(folder, "storage.key").unwrap();
    let person = PersonalKey::new(Identifier::ours("ana").unwrap(), None).unwrap();
    let event = NewEvent {
        schema_version: Whole::new(1).unwrap(),
        body: StoredEventBodyClear::new(Object::new(Vec::new()).unwrap()).unwrap(),
    };
    let batch = Batch {
        stream: StreamName {
            kind: StreamKind::Mission,
            id: Identifier::ours("m1").unwrap(),
        },
        after: EventNumber::new(after).map_or(Known::Nothing, Known::UpTo),
        owner: Owner::Person(person),
        room: Room::Common,
        events: List::new(vec![event]).unwrap(),
    };
    store.append(&batch).unwrap();
}

fn events(folder: &Folder) -> usize {
    let missions = folder.path("data/streams/mission/m1");
    fs::read_dir(missions).unwrap().count()
}

/// The orders that are offered, with their configuration.
fn offered(folder: &Folder) -> [String; 2] {
    let file = path(folder, "nucifraga.toml");
    ["--undo", "--keep"].map(|option| format!("nucifraga restore {option} --config {file}"))
}

#[test]
fn sto_4_10_a_backup_is_made_checked_restored_undone_and_accepted() {
    let folder = kept();
    let made = order(&folder, &["backup", "@copy"]);
    assert_eq!(made.exit, 0, "{}", made.said);
    let lines: Vec<&str> = made.said.lines().collect();
    let start = format!("The backup is complete: {}, ", path(&folder, "copy"));
    assert!(
        lines[0].starts_with(&start) && lines[0].ends_with(" KiB."),
        "{}",
        made.said
    );
    assert_eq!(
        lines[1..],
        ["It does not include storage.key. Keep that one apart."]
    );

    let checked = run(&folder, &["verify-backup", "@copy"]);
    assert_eq!(checked.exit, 0);
    assert!(
        checked.said.starts_with("The backup of 20")
            && checked.said.ends_with(" UTC is complete and unaltered.\n")
    );

    write(&folder, 1);
    let restored = order(&folder, &["restore", "@copy"]);
    assert_eq!(
        (restored.exit, events(&folder)),
        (0, 1),
        "{}",
        restored.said
    );
    let lines: Vec<&str> = restored.said.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(
        lines[0].starts_with("The backup of 20")
            && lines[0].ends_with(" was restored. What was done after that date is not here.")
    );
    let [undo, keep] = offered(&folder);
    assert!(
        lines[1].starts_with("What there was before is kept in replaced and takes "),
        "{}",
        lines[1]
    );
    let end = format!(
        " KiB. If the restore is not the right one, run: {undo}. If it is, this frees that space: {keep}."
    );
    assert!(lines[1].ends_with(&end), "{}", lines[1]);

    let again = order(&folder, &["restore", "@copy"]);
    assert_eq!(again.exit, 4);
    assert_eq!(
        again.said,
        format!(
            "NUC_STO_LOCKED There is already a restore, and what there was before it is still kept. Nothing was touched. To go back: {undo}. If what was restored is right, first run {keep}, and then restore the other one.\n"
        )
    );
    assert_eq!(order(&folder, &["restore", "@copy", "--again"]).exit, 0);

    let undone = order(&folder, &["restore", "--undo"]);
    assert_eq!(
        (undone.exit, undone.said.as_str()),
        (0, "What there was before the restore is back.\n")
    );
    assert_eq!(events(&folder), 2);
    let nothing = "NUC_STO_NOTHING_KEPT Nothing is kept from before a restore. Nothing was touched. To return to an earlier state, restore a backup of then.\n";
    for option in ["--undo", "--keep"] {
        let ended = order(&folder, &["restore", option]);
        assert_eq!((ended.exit, ended.said.as_str()), (1, nothing));
    }

    assert_eq!(order(&folder, &["restore", "@copy"]).exit, 0);
    let accepted = order(&folder, &["restore", "--keep"]);
    assert_eq!(
        (accepted.exit, accepted.said.as_str()),
        (
            0,
            "The restored state stays, and there is no way back to the one before.\n"
        )
    );
    assert!(!folder.path("data/replaced").exists());
}

#[test]
fn ops_3_3_a_restore_apart_does_not_touch_the_storage_in_use() {
    let folder = kept();
    assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
    let used = open(&folder, "storage.key").unwrap();
    let apart = order(&folder, &["restore", "@copy", "--to", "@rehearsal"]);
    drop(used);
    assert_eq!(apart.exit, 0, "{}", apart.said);
    let end = format!(
        "\nIt was restored apart, in {}. The data in use was not touched.\n",
        path(&folder, "rehearsal")
    );
    assert!(apart.said.ends_with(&end), "{}", apart.said);
    assert!(folder.path("rehearsal/format").exists() && !folder.path("data/replaced").exists());
    let again = order(&folder, &["restore", "@copy", "--to", "@rehearsal"]);
    assert_eq!(again.exit, 1);
    let rehearsal = path(&folder, "rehearsal");
    assert_eq!(
        again.said,
        format!(
            "NUC_STO_NOT_EMPTY The folder {rehearsal} is not empty. Nothing was written or deleted. Give an empty folder, or one that does not exist yet.\n"
        )
    );
}

/// In another computer there is only the backup and `storage.key` (FMT-5.7).
#[test]
fn fmt_5_7_a_restore_does_not_ask_for_the_key_that_signs_the_record() {
    let folder = kept();
    assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
    fs::remove_dir_all(folder.path("data")).unwrap();
    fs::remove_file(folder.path("audit.key")).unwrap();
    assert_eq!(order(&folder, &["backup", "@other"]).exit, 3);
    let restored = order(&folder, &["restore", "@copy"]);
    assert_eq!(
        (restored.exit, events(&folder)),
        (0, 1),
        "{}",
        restored.said
    );
    assert_eq!(restored.said.lines().count(), 1);
    // Nor for its key of the configuration. Of the rest, everything is asked for.
    folder
        .configured(&REQUIRED.replace("signing_key = { file = \"/etc/nucifraga/audit.key\" }", ""));
    assert_eq!(order(&folder, &["restore", "--keep"]).exit, 1);
    folder.configured(&with("server", "other = 1"));
    assert_eq!(order(&folder, &["restore", "--keep"]).exit, 3);
}

#[test]
fn sto_4_12_with_damage_each_command_says_what_was_damaged() {
    let folder = kept();
    let batch = "streams/mission/m1/000000000001";
    folder.write(&format!("data/{batch}"), "half");
    let refused = order(&folder, &["backup", "@copy"]);
    assert_eq!(refused.exit, 5);
    assert_eq!(
        refused.said,
        format!(
            "NUC_STO_DAMAGED What had to be copied is damaged: {batch}. The backup was not made. The data was not touched. Keep the earlier backups. To copy everything as it is, with a note of what is damaged, repeat it with --with-damage.\n"
        )
    );
    assert!(!folder.path("copy").exists());
    let made = order(&folder, &["backup", "@copy", "--with-damage"]);
    assert_eq!(made.exit, 0);
    assert!(
        made.said
            .ends_with("\nIt was copied as it is, also what is damaged. Damaged items: 1.\n")
    );
    let checked = run(&folder, &["verify-backup", "@copy"]);
    let told =
        format!("This was already damaged when the backup was made: {batch}.\nThe backup of 20");
    assert!(
        checked.exit == 0 && checked.said.starts_with(&told),
        "{}",
        checked.said
    );
    let restored = order(&folder, &["restore", "@copy"]);
    let told = format!(
        "This was already damaged in the backup: {batch}. It stays closed.\nThe backup of 20"
    );
    assert!(
        restored.exit == 0 && restored.said.starts_with(&told),
        "{}",
        restored.said
    );
    // A key that was already damaged comes back too.
    assert_eq!(order(&folder, &["restore", "--keep"]).exit, 0);
    let ana = fs::read_dir(folder.path("data/keys/ana"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    let key = format!("keys/ana/{}", ana.file_name().to_str().unwrap());
    folder.write(&format!("data/{key}"), "half");
    assert_eq!(order(&folder, &["restore", "@copy"]).exit, 0);
    let undone = order(&folder, &["restore", "--undo"]);
    assert_eq!(
        undone.said,
        format!(
            "This key was already damaged, or did not open, before the restore: {key}. What it encrypts stays closed.\nWhat there was before the restore is back.\n"
        )
    );
}

/// Of what is wrong, the beginning of what is said, of what it speaks and the code of exit.
type Case = (
    &'static str,
    fn(&Folder),
    &'static [&'static str],
    &'static str,
    &'static str,
    i64,
);

const CASES: [Case; 18] = [
    (
        "another key",
        |folder| folder.write("storage.key", &"3c".repeat(32)),
        &["backup", "@other"],
        "The key of storage.key does not open the data.",
        "storage.key",
        3,
    ),
    (
        "another key",
        |folder| folder.write("storage.key", &"3c".repeat(32)),
        &["restore", "@copy"],
        "The key of storage.key does not open the data.",
        "storage.key",
        3,
    ),
    (
        "one key",
        |folder| one_key(folder, "data"),
        &["backup", "@other", "--with-damage"],
        "The rest opens with storage.key, but not this key, which is needed for everything new: keys/_/company-",
        "keys/_/company-",
        3,
    ),
    (
        "a file that everything needs",
        |folder| folder.write("data/installation", "half"),
        &["backup", "@other", "--with-damage"],
        "A file without which no backup would serve is damaged: installation.",
        "installation",
        5,
    ),
    (
        "no storage",
        |folder| fs::remove_file(folder.path("data/format")).unwrap(),
        &["backup", "@other"],
        "The storage folder holds something that is not of Nucifraga",
        "format",
        5,
    ),
    (
        "a later version",
        |folder| folder.write("data/format", "nucifraga 2\n"),
        &["backup", "@other"],
        "The data was written by a newer version",
        "",
        4,
    ),
    (
        "a restore half done",
        |folder| {
            fs::create_dir(folder.path("data/restoring")).unwrap();
            folder.write("data/restoring/format", "nucifraga 1\n");
            folder.write("data/restoring/complete", "undo\n-\nformat\n");
        },
        &["backup", "@other"],
        "A restore was left half done.",
        "storage.path",
        4,
    ),
    (
        "a restore half done whose mark is damaged",
        |folder| {
            fs::create_dir(folder.path("data/restoring")).unwrap();
            folder.write("data/restoring/complete", "");
        },
        &["backup", "@other"],
        "What a restore left is damaged: restoring/complete.",
        "restoring/complete",
        5,
    ),
    (
        "a key half changed",
        |folder| folder.write("data/changing", ""),
        &["backup", "@other"],
        "Some of the data opens with the old key",
        "storage.key",
        3,
    ),
    (
        "a folder with something",
        |_| {},
        &["backup", "@copy"],
        "The folder {path} is not empty.",
        "{path}",
        1,
    ),
    (
        "a folder that cannot be made",
        |_| {},
        &["backup", "@not/there"],
        "The folder {path} cannot be read or written.",
        "{path}",
        4,
    ),
    (
        "no backup",
        |_| {},
        &["restore", "@nothing"],
        "{path} cannot be read, or is not what this command expects.",
        "{path}",
        2,
    ),
    (
        "a folder without a backup",
        |folder| fs::create_dir(folder.path("empty")).unwrap(),
        &["restore", "@empty"],
        "The backup is not complete or was altered: backup.json.",
        "backup.json",
        5,
    ),
    (
        "an altered backup",
        |folder| folder.write("copy/format", "nucifraga 1"),
        &["restore", "@copy"],
        "The backup is not complete or was altered: format.",
        "format",
        5,
    ),
    (
        "a backup of a later version",
        |folder| folder.write("copy/format", "nucifraga 2\n"),
        &["restore", "@copy"],
        "The data was written by a newer version",
        "",
        4,
    ),
    (
        "a place that cannot be made",
        |_| {},
        &["restore", "@copy", "--to", "@not/there"],
        "The disk of {path} refused {path}, and nothing was restored there.",
        "{path}",
        4,
    ),
    (
        "nothing kept",
        |_| {},
        &["restore", "--undo"],
        "Nothing is kept from before a restore.",
        "storage.path",
        1,
    ),
    (
        "what was kept has lost what everything needs",
        |folder| {
            assert_eq!(order(folder, &["restore", "@copy"]).exit, 0);
            folder.write("data/replaced/keys/_/names", "half");
        },
        &["restore", "--undo"],
        "This is damaged or missing: replaced/keys/_/names.",
        "replaced/keys/_/names",
        5,
    ),
];

/// The key in use of the company is one of another place.
fn one_key(folder: &Folder, data: &str) {
    let keys = folder.path(&format!("{data}/keys/_"));
    let names = fs::read_dir(&keys)
        .unwrap()
        .map(|entry| entry.unwrap().path());
    let company: PathBuf = names
        .max_by_key(|path| path.to_str().unwrap().contains("company"))
        .unwrap();
    fs::copy(keys.join("names"), company).unwrap();
}

#[test]
fn ops_1_3_each_reason_why_a_backup_is_not_made_or_restored_has_its_text_and_its_report() {
    let mut exits = BTreeSet::from([0]);
    for (what, harm, words, said, about, exit) in CASES {
        let folder = kept();
        assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
        harm(&folder);
        let words = [words, &["--config", "@nucifraga.toml"]].concat();
        let given = words
            .iter()
            .rev()
            .filter_map(|word| word.strip_prefix('@'))
            .nth(1);
        let given = given.map(|name| path(&folder, name)).unwrap_or_default();
        let [said, about] = [said, about].map(|text| text.replace("{path}", &given));
        let report = report(&folder, &words);
        let finding = &report.findings.items()[0];
        assert!(
            finding.message.as_str().starts_with(&said),
            "{what}: {}",
            finding.message.as_str()
        );
        let is_whole = !about.ends_with('-');
        let is_told = finding.about.as_str() == about
            || (!is_whole && finding.about.as_str().starts_with(&about));
        assert!(is_told, "{what}: {}", finding.about.as_str());
        assert_eq!(report.exit_code.get(), exit, "{what}");
        assert!(run(&folder, &words).said.contains(&said), "{what}");
        assert!(!folder.path("other").exists(), "{what}");
        exits.insert(exit);
    }
    // The table of OPS-1.1, but 6, which in this version no command gives.
    assert_eq!(exits, BTreeSet::from([0, 1, 2, 3, 4, 5]));
}

/// The same when it goes well.
#[test]
fn ops_1_3_the_notes_of_a_report_are_the_sentences() {
    let folder = kept();
    let config = ["--config", "@nucifraga.toml"];
    for words in [
        &["backup", "@copy"][..],
        &["verify-backup", "@copy"],
        &["restore", "@copy"],
        &["restore", "@copy", "--again"],
        &["restore", "@copy", "--to", "@rehearsal"],
        &["restore", "--keep"],
        &["restore", "@copy"],
        &["restore", "--undo"],
    ] {
        let words = if words[0] == "verify-backup" {
            words.to_vec()
        } else {
            [words, &config].concat()
        };
        let report = report(&folder, &words);
        assert_eq!(report.exit_code.get(), 0, "{words:?}");
        assert!(report.findings.items().is_empty() && !report.notes.items().is_empty());
    }
}

/// A backup of a storage of another kind: more is wrong than what a report admits.
#[test]
fn sto_4_2_of_many_things_the_first_990_are_said_and_how_many_are_left() {
    let folder = kept();
    assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
    for number in 0..1_001 {
        fs::write(folder.path(&format!("copy/x{number:04}")), "").unwrap();
    }
    let report = report(&folder, &["verify-backup", "@copy"]);
    let findings = report.findings.items();
    assert_eq!(findings.len(), 991);
    assert_eq!(findings[989].about.as_str(), "x0989");
    let last = findings[990].message.as_str();
    assert!(last.starts_with("There are 11 more like these."), "{last}");
    assert_eq!(report.exit_code.get(), 5);
}

/// The same of what cannot be copied, with another thing to do.
#[test]
fn sto_4_2_a_backup_tells_the_first_990_too_and_how_many_are_left() {
    let folder = kept();
    for number in 1..=1_001 {
        folder.write(&format!("data/streams/mission/m1/{number:012}"), "half");
    }
    let report = report(&folder, &["backup", "@copy", "--config", "@nucifraga.toml"]);
    let findings = report.findings.items();
    assert_eq!(findings.len(), 991);
    let last = findings[990].message.as_str();
    assert!(last.starts_with("There are 11 more like these."), "{last}");
    assert!(!last.contains("another backup"), "{last}");
    assert_eq!(report.exit_code.get(), 5);
}

/// The same of the keys that prevent a change.
#[test]
fn sto_4_2_a_change_of_key_tells_the_first_990_too_and_how_many_are_left() {
    let folder = kept();
    folder.write("new.key", &"3c".repeat(32));
    for number in 1..=1_001 {
        folder.write(&format!("data/keys/ana/c{number:04}"), "half");
    }
    let words = [
        "change",
        "@new.key",
        "--config",
        "@nucifraga.toml",
        "--json",
    ];
    let ended = run(&folder, &[&["keys"], &words[..]].concat());
    let report = Report::read(ended.said.as_bytes()).unwrap();
    let findings = report.findings.items();
    assert_eq!(findings.len(), 991);
    assert_eq!(findings[989].about.as_str(), "keys/ana/c0990");
    let last = findings[990].message.as_str();
    assert!(last.starts_with("There are 11 more like these."), "{last}");
    assert_eq!((report.exit_code.get(), ended.exit), (5, 5));
}

/// The orders that are offered are taken by a shell as they were meant, and fit in a report.
#[cfg(unix)]
#[test]
fn txt_1_2_the_orders_that_are_offered_are_ready_to_be_copied() {
    use super::super::restore::what_is_kept;
    use crate::texts::Value;
    for name in [
        "/etc/nucifraga.toml",
        "/etc/of ana/it's $HOME `ls`.toml",
        "relative.toml",
    ] {
        let values = what_is_kept(std::path::Path::new(name), Some(1));
        let undo = values.iter().find(|(key, _)| *key == "undo").unwrap();
        let Value::Whole(order) = &undo.1 else {
            panic!("it is whole")
        };
        let script = order.replacen("nucifraga", "printf '%s\\n'", 1);
        let said = std::process::Command::new("sh")
            .args(["-c", &script])
            .output()
            .unwrap();
        let said = String::from_utf8(said.stdout).unwrap();
        assert_eq!(said, format!("restore\n--undo\n--config\n{name}\n"));
    }
    // What cannot be copied whole does not look as if it could.
    let not_text = std::os::unix::ffi::OsStringExt::from_vec(b"/etc/a\xffb.toml".to_vec());
    let not_text: OsString = not_text;
    for name in [
        format!("/{}", "a".repeat(100)).into(),
        "'".repeat(30).into(),
        "/etc/a\nb.toml".into(),
        "/etc/a\u{200b}b.toml".into(),
        "/etc/a.toml ".into(),
        " a.toml".into(),
        not_text,
    ] {
        let values = what_is_kept(std::path::Path::new(&name), None);
        for (key, option) in [("undo", "--undo"), ("keep", "--keep")] {
            let order = Value::Whole(format!("nucifraga restore {option} --config …"));
            assert!(values.contains(&(key, order)), "{values:?}");
        }
    }
    let long = format!("/{}", "a b/".repeat(200));
    let values = what_is_kept(std::path::Path::new(&long), Some(u64::MAX));
    for language in [Language::English, Language::Spanish] {
        let catalog = crate::texts::Catalog::of(language).unwrap();
        for key in ["restore.kept", "restore.kept-unknown"] {
            let text = catalog.fill(key, &values).unwrap();
            assert!(text.chars().count() <= 500, "{key}");
        }
        let next = catalog
            .fill("nuc_sto_locked.restored-before.next", &values)
            .unwrap();
        assert!(next.chars().count() <= 500);
    }
}

/// What a disk refuses, which no test can ask of a true one.
#[test]
fn ops_1_3_what_the_disk_refuses_has_its_text() {
    use std::path::Path;

    use nucifraga_store::{BackupFailure, Moment, OpenFailure, RestoreFailure, Unfit};

    use super::super::backup::why;
    use super::super::restore::{refused, refused_apart};
    use crate::answer::Answer;
    let [storage, place] = ["/data", "/copy"].map(Path::new);
    let blobs = nucifraga_ports::StoredPath::ours("blobs/mission").unwrap();
    let unfit = || BackupFailure::Unfit(vec![Unfit::Refused(blobs.clone())]);
    let said = |(faults, notes)| {
        let answer = Answer::new("backup", faults, notes);
        let catalog = crate::texts::Catalog::of(Language::English).unwrap();
        Ended {
            said: answer.sentences(&catalog).unwrap(),
            exit: answer.exit(),
        }
    };
    let alone = said(why(storage, place, unfit()));
    assert_eq!(alone.exit, 4);
    let start = "NUC_STO_UNAVAILABLE What had to be copied cannot be read: blobs/mission.";
    assert!(alone.said.starts_with(start), "{}", alone.said);
    let essential = BackupFailure::Unfit(vec![Unfit::RefusedEssential(blobs.clone())]);
    let essential = said(why(storage, place, essential));
    let start =
        "NUC_STO_UNAVAILABLE Something without which no backup would serve cannot be read: ";
    assert!(essential.said.starts_with(start) && !essential.said.contains("--with-damage"));
    let (reason, files) = (Box::new(unfit()), vec![blobs.clone()]);
    let left = said(why(storage, place, BackupFailure::Left { reason, files }));
    assert_eq!(left.exit, 4);
    let note = "Part of what was written could not be deleted: blobs/mission.";
    assert!(
        left.said.starts_with(&alone.said) && left.said.contains(note),
        "{}",
        left.said
    );
    let file = Path::new("a.toml");
    let half_done = || RestoreFailure::Refused(Moment::Cut, Some(blobs.clone()));
    let cut = said((refused_apart(file, place, half_done()), Vec::new()));
    let start = "NUC_STO_UNAVAILABLE The disk of /copy refused blobs/mission, and the restore was left half done there.";
    assert!(cut.exit == 4 && cut.said.starts_with(start), "{}", cut.said);
    let cut = said((refused(file, storage, half_done()), Vec::new()));
    let start = "NUC_STO_UNAVAILABLE The disk of /data refused blobs/mission, and the restore was left half done.";
    assert!(cut.exit == 4 && cut.said.starts_with(start), "{}", cut.said);
    // The folder itself, as it was written; and one inside is cut like any other value (TXT-1.5).
    let cut = said((
        refused(file, storage, RestoreFailure::Refused(Moment::Cut, None)),
        Vec::new(),
    ));
    let start =
        "NUC_STO_UNAVAILABLE The disk of /data refused /data, and the restore was left half done.";
    assert!(cut.said.starts_with(start), "{}", cut.said);
    let long = nucifraga_ports::StoredPath::ours(&format!("blobs/{}", "a".repeat(200)));
    let long = RestoreFailure::Refused(Moment::Cut, Some(long.unwrap()));
    let cut = said((refused(file, storage, long), Vec::new()));
    let shown = format!("refused blobs/{}…{}, and", "a".repeat(54), "a".repeat(39));
    assert!(cut.said.contains(&shown), "{}", cut.said);
    let restoring = RestoreFailure::Storage(OpenFailure::Restoring(
        nucifraga_ports::StoredPath::ours("restoring").unwrap(),
    ));
    let restoring = said((refused(file, storage, restoring), Vec::new()));
    let start = "NUC_STO_UNAVAILABLE The folder restoring cannot be read or written.";
    assert!(restoring.said.starts_with(start), "{}", restoring.said);
}

/// Each row of the table of STO-4.11, in the storage and apart, and what a start says of the same.
#[test]
fn sto_4_11_each_moment_of_a_restore_has_its_text() {
    use std::path::Path;

    use nucifraga_store::{Moment, OpenFailure, RestoreFailure};

    use super::super::restore::{refused, refused_apart};
    use super::super::storage::not_open;
    use crate::answer::{Answer, Faults};
    let (file, folder) = (Path::new("a.toml"), Path::new("/data"));
    let inside = || Some(nucifraga_ports::StoredPath::ours("blobs/mission").unwrap());
    let said = |faults: Faults| {
        let answer = Answer::new("restore", faults, Vec::new());
        assert_eq!(answer.exit(), 4);
        let catalog = crate::texts::Catalog::of(Language::English).unwrap();
        answer.sentences(&catalog).unwrap()
    };
    let start = "NUC_STO_UNAVAILABLE The disk of /data refused blobs/mission";
    for (moment, of_storage, of_apart) in [
        (
            Moment::NotRestored,
            ", and nothing was restored.",
            Some(", and nothing was restored there."),
        ),
        (Moment::NotBegun, ". An earlier restore was finished,", None),
        (
            Moment::Cut,
            ", and the restore was left half done.",
            Some(", and the restore was left half done there."),
        ),
        (
            Moment::NotCertain,
            ". All is in its place,",
            Some(". All was restored there,"),
        ),
        (
            Moment::NotAccepted,
            ". It is not certain that what there was before was deleted.",
            None,
        ),
    ] {
        let reason = || RestoreFailure::Refused(moment, inside());
        let told = said(refused(file, folder, reason()));
        assert!(told.starts_with(&format!("{start}{of_storage}")), "{told}");
        if let Some(of_apart) = of_apart {
            let told = said(refused_apart(file, folder, reason()));
            assert!(told.starts_with(&format!("{start}{of_apart}")), "{told}");
        }
    }
    for (failure, moment) in [
        (OpenFailure::RestoreCut(inside()), Moment::Cut),
        (OpenFailure::RestoreNotCertain(inside()), Moment::NotCertain),
    ] {
        let of_an_order = said(refused(
            file,
            folder,
            RestoreFailure::Refused(moment, inside()),
        ));
        assert_eq!(said(not_open(folder, failure).into()), of_an_order);
    }
}

/// The path of what could not be read, also if it is not of the copy itself.
#[test]
fn ops_1_3_a_backup_says_of_what_it_speaks() {
    use std::path::Path;

    use nucifraga_store::{BackupFailure, OpenFailure};

    use super::super::backup::why;
    use crate::answer::Answer;
    let path = |path| nucifraga_ports::StoredPath::ours(path).unwrap();
    let catalog = crate::texts::Catalog::of(Language::English).unwrap();
    for (failure, about) in [
        (OpenFailure::Refused(path("copying")), "copying"),
        (OpenFailure::Restoring(path("replaced")), "replaced"),
        (OpenFailure::Unavailable, "storage.path"),
    ] {
        let [storage, place] = ["/data", "/copy"].map(Path::new);
        let (faults, notes) = why(storage, place, BackupFailure::Storage(failure));
        let json = Answer::new("backup", faults, notes).json(&catalog).unwrap();
        let report = Report::read(json.as_bytes()).unwrap();
        assert_eq!(report.findings.items()[0].about.as_str(), about);
    }
}

/// That one was ended first is said also if what was asked for then fails; and what stays there, by its path.
#[test]
fn sto_4_11_a_restore_that_was_ended_first_is_said_also_after_a_failure() {
    let folder = kept();
    assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
    assert_eq!(order(&folder, &["restore", "@copy"]).exit, 0);
    // As the cut of an undoing leaves it: another order ends it, and then there is nothing to accept.
    let names = fs::read_dir(folder.path("data/replaced")).unwrap();
    let names = names.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let names: Vec<String> = names.map(|name| format!("{name}\n")).collect();
    folder.write(
        "data/replaced/complete",
        &format!("undo\n-\n{}", names.concat()),
    );
    let accepted = order(&folder, &["restore", "--keep"]);
    assert_eq!(accepted.exit, 1);
    assert!(
        accepted.said.starts_with("NUC_STO_NOTHING_KEPT"),
        "{}",
        accepted.said
    );
    let said = "Nothing is kept from before a restore. An earlier restore was finished. Nothing else was touched. To return";
    assert!(accepted.said.contains(said), "{}", accepted.said);
    let note = "A restore that had been cut was finished first.\n";
    assert!(accepted.said.ends_with(note), "{}", accepted.said);
}

/// What is no longer needed and stays there is no failure (STO-4.11), and every order says it with its text and in its place.
#[test]
fn txt_3_each_order_says_what_the_disk_does_not_let_go_and_then_what_it_ended_first() {
    use std::path::Path;

    use nucifraga_contracts::UtcInstant;
    use nucifraga_store::{Accepted, Before, Restored, Resumed, Undone};

    use super::super::restore::{In, said_of_accepted, said_of_restored, said_of_undone};
    use crate::answer::{Answer, Faults};
    let (file, folder) = (Path::new("a.toml"), Path::new("/data"));
    let is_resumed = Resumed::Restore;
    let left = || vec![nucifraga_ports::StoredPath::ours("restoring").unwrap()];
    let restored = || Restored {
        at: UtcInstant::ours("2026-12-23T10:00:00.000Z").unwrap(),
        damaged: Vec::new(),
        is_resumed,
        before: Before::Nothing,
        left: left(),
    };
    let undone = Undone {
        closed: Vec::new(),
        is_resumed,
        left: left(),
    };
    let accepted = Accepted {
        is_resumed,
        left: left(),
    };
    let catalog = crate::texts::Catalog::of(Language::English).unwrap();
    for notes in [
        said_of_restored(file, In::Storage(folder), restored()),
        said_of_restored(file, In::Apart(folder), restored()),
        said_of_undone(folder, undone),
        said_of_accepted(folder, accepted),
    ] {
        let answer = Answer::new("restore", Faults::default(), notes);
        assert_eq!(answer.exit(), 0);
        let said = answer.sentences(&catalog).unwrap();
        let mut last = said.lines().rev();
        let resumed = "A restore that had been cut was finished first.";
        assert_eq!(last.next(), Some(resumed));
        let start = "The disk of /data did not let restoring be deleted";
        assert!(last.next().unwrap().starts_with(start), "{said}");
    }
}

/// The same of a backup that is not restored, after an earlier restore was ended.
#[test]
fn sto_4_11_a_backup_that_is_not_restored_says_that_another_one_was_ended_first() {
    let folder = kept();
    assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
    assert_eq!(order(&folder, &["restore", "@copy"]).exit, 0);
    // As the cut of a restore of another backup leaves it, with all still to come in.
    let names = ["format", "installation", "keys", "streams"];
    fs::create_dir(folder.path("data/restoring")).unwrap();
    for name in names {
        let to = folder.path(&format!("data/restoring/{name}"));
        fs::rename(folder.path(&format!("data/{name}")), to).unwrap();
    }
    let complete = format!("again\n{}\n{}\n", "a".repeat(64), names.join("\n"));
    folder.write("data/restoring/complete", &complete);
    let hash = format!("{}\n", "a".repeat(64));
    folder.write("data/restoring/backup.sha256", &hash);
    let refused = order(&folder, &["restore", "@copy"]);
    assert_eq!(refused.exit, 4);
    assert!(
        refused.said.starts_with("NUC_STO_LOCKED"),
        "{}",
        refused.said
    );
    let said =
        "is still kept. An earlier restore was finished. Nothing else was touched. To go back";
    assert!(refused.said.contains(said), "{}", refused.said);
    let note = "A restore that had been cut was finished first.\n";
    assert!(refused.said.ends_with(note), "{}", refused.said);
}

/// Also what that one left there, in the storage and apart.
#[test]
fn sto_4_11_what_an_earlier_restore_left_is_said_also_after_a_failure() {
    use std::path::Path;

    use nucifraga_store::{RestoreFailure, Resumed, Unrestored};

    use super::super::restore::{In, not_restored};
    use crate::answer::Answer;
    let [file, source, folder] = ["a.toml", "/copy", "/data"].map(Path::new);
    let catalog = crate::texts::Catalog::of(Language::English).unwrap();
    for place in [In::Storage(folder), In::Apart(folder)] {
        let unrestored = Unrestored {
            reason: RestoreFailure::NotEmpty,
            is_resumed: Resumed::Restore,
            left: vec![nucifraga_ports::StoredPath::ours("restoring").unwrap()],
        };
        let (faults, notes) = not_restored(file, source, place, unrestored);
        let said = Answer::new("restore", faults, notes)
            .sentences(&catalog)
            .unwrap();
        let mut last = said.lines().rev();
        let resumed = "A restore that had been cut was finished first.";
        assert_eq!(last.next(), Some(resumed));
        let start = "The disk of /data did not let restoring be deleted";
        assert!(last.next().unwrap().starts_with(start), "{said}");
    }
}

/// The start and every order in the storage say it with the way out that ends it; apart, that is not the way out.
#[test]
fn sto_4_11_what_a_restore_left_damaged_has_its_own_text() {
    use std::path::Path;

    use nucifraga_store::{OpenFailure, RestoreFailure};

    use super::super::restore::{refused, refused_apart};
    use super::super::storage::not_open;
    use crate::answer::{Answer, Faults};
    let (file, folder) = (Path::new("a.toml"), Path::new("/data"));
    let said = |faults: Faults| {
        let answer = Answer::new("restore", faults, Vec::new());
        assert_eq!(answer.exit(), 5);
        let catalog = crate::texts::Catalog::of(Language::English).unwrap();
        answer.sentences(&catalog).unwrap()
    };
    let path = |path| nucifraga_ports::StoredPath::ours(path).unwrap();
    let item = "NUC_STO_DAMAGED This is damaged or missing: replaced/format.";
    let left = "NUC_STO_DAMAGED What a restore left is damaged: replaced/format.";
    let stray = "NUC_STO_DAMAGED A restore was left half done, and there is something that it does not expect: replaced/format. It was not used or touched. Move it";
    for (failure, start, apart) in [
        (
            OpenFailure::LeftByRestore(path("replaced/format")),
            left,
            item,
        ),
        // Whatever the folder, to move it is what ends the restore.
        (
            OpenFailure::NotOfRestore(path("replaced/format")),
            stray,
            stray,
        ),
        (OpenFailure::Damaged(path("replaced/format")), item, item),
    ] {
        let told = said(not_open(folder, failure.clone()).into());
        assert!(told.starts_with(start), "{told}");
        let reason = || RestoreFailure::Storage(failure.clone());
        assert_eq!(said(refused(file, folder, reason())), told);
        let told = said(refused_apart(file, folder, reason()));
        assert!(told.starts_with(apart), "{told}");
    }
}

/// What it does not name would be deleted, with what there is now: as somebody who copies an older `complete` over it leaves it.
#[test]
fn sto_4_11_a_mark_that_names_less_than_there_is_loses_nothing() {
    let folder = kept();
    assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
    assert_eq!(order(&folder, &["restore", "@copy"]).exit, 0);
    folder.write("data/replaced/complete", "undo\n-\nformat\n");
    let start = "NUC_STO_DAMAGED A restore was left half done, and there is something that it does not expect: replaced/installation.";
    for words in [
        &["restore", "--undo"][..],
        &["restore", "--keep"],
        &["restore", "@copy"],
        &["restore", "@copy", "--again"],
        &["backup", "@other"],
    ] {
        let refused = order(&folder, words);
        assert_eq!(refused.exit, 5, "{words:?}");
        assert!(refused.said.starts_with(start), "{}", refused.said);
        for name in [
            "installation",
            "keys",
            "replaced/installation",
            "replaced/keys",
        ] {
            assert!(folder.path("data").join(name).exists(), "{words:?}: {name}");
        }
    }
}

/// Whoever restored a backup there would lose what was written since.
#[test]
fn sto_4_11_what_is_in_the_way_of_a_restore_does_not_advise_restoring() {
    let folder = kept();
    assert_eq!(order(&folder, &["backup", "@copy"]).exit, 0);
    folder.write("data/replaced", "of somebody");
    let said = "NUC_STO_DAMAGED Something is in a place that a restore needs: replaced. \
        It was not used or touched. Move it out of this folder. That alone needs no restore, and until then restore does not work here.\n";
    for words in [
        &["restore", "@copy"][..],
        &["restore", "@copy", "--again"],
        &["restore", "--undo"],
        &["restore", "--keep"],
    ] {
        let refused = order(&folder, words);
        assert_eq!((refused.exit, &*refused.said), (5, said), "{words:?}");
    }
    assert_eq!(order(&folder, &["backup", "@other"]).exit, 0);
    fs::rename(folder.path("data/replaced"), folder.path("moved")).unwrap();
    assert_eq!(order(&folder, &["restore", "@copy"]).exit, 0);
}

/// Every reason that an order may give once it ended an earlier restore: none denies it.
#[test]
fn sto_4_11_after_an_earlier_restore_no_error_says_that_nothing_was_touched() {
    use std::path::Path;

    use nucifraga_store::{
        Moment, OpenFailure, RestoreFailure, Resumed, Unrestored, VerifyFailure,
    };

    use super::super::restore::{In, not_restored};
    use crate::answer::Answer;
    use crate::texts::Catalog;
    let [file, source, folder] = ["a.toml", "/copy", "/data"].map(Path::new);
    let path = |path| nucifraga_ports::StoredPath::ours(path).unwrap();
    let of_storage = RestoreFailure::Storage;
    let reasons = || {
        vec![
            (RestoreFailure::RestoredBefore, true),
            (RestoreFailure::NothingKept, true),
            (RestoreFailure::NotEmpty, true),
            (RestoreFailure::Refused(Moment::NotAccepted, None), true),
            (RestoreFailure::Refused(Moment::NotBegun, None), false),
            (RestoreFailure::Refused(Moment::Cut, None), false),
            (RestoreFailure::Refused(Moment::NotCertain, None), false),
            (of_storage(OpenFailure::Key), true),
            (
                of_storage(OpenFailure::OneKey(path("replaced/keys/_/a"))),
                true,
            ),
            (of_storage(OpenFailure::Newer), true),
            (
                of_storage(OpenFailure::Damaged(path("replaced/format"))),
                true,
            ),
            (RestoreFailure::Backup(VerifyFailure::Unavailable), false),
            (RestoreFailure::Backup(VerifyFailure::Newer), true),
            (RestoreFailure::Backup(VerifyFailure::NoFolder), true),
            (
                RestoreFailure::Backup(VerifyFailure::Damaged(vec![path("format"); 1_000])),
                true,
            ),
        ]
    };
    for (language, earlier, denials) in [
        (
            Language::English,
            "An earlier restore was finished. Nothing else was touched.",
            ["othing was", "othing else"],
        ),
        (
            Language::Spanish,
            "Se terminó una restauración anterior. No se tocó nada más.",
            ["o se tocó", "se borró"],
        ),
    ] {
        let catalog = Catalog::of(language).unwrap();
        for place in [In::Storage(folder), In::Apart(folder)] {
            for (reason, denies) in reasons() {
                // Apart, no other restore goes before what the disk refuses.
                if matches!(
                    (place, &reason),
                    (In::Apart(_), RestoreFailure::Refused(..))
                ) {
                    continue;
                }
                let said = |is_resumed| {
                    let unrestored = Unrestored {
                        reason: reason.clone(),
                        is_resumed,
                        left: Vec::new(),
                    };
                    let (faults, notes) = not_restored(file, source, place, unrestored);
                    let answer = Answer::new("restore", faults, notes);
                    answer.sentences(&catalog).unwrap()
                };
                let told = said(Resumed::Restore);
                let first = told.lines().next().unwrap();
                assert_eq!(first.contains(earlier), denies, "{told}");
                let rest = told.replace(earlier, "");
                assert!(
                    !denials.iter().any(|denial| rest.contains(denial)),
                    "{told}"
                );
                assert!(!said(Resumed::Nothing).contains(earlier));
            }
        }
    }
}

/// What a backup leaves out is said, and it is no failure.
#[test]
fn sto_4_12_what_is_of_nobody_is_said() {
    let folder = kept();
    folder.write("data/notes.txt", "of somebody");
    let made = order(&folder, &["backup", "@copy"]);
    assert_eq!(made.exit, 0);
    let first = made.said.lines().next();
    let said = "This is not of Nucifraga and was not copied: notes.txt.";
    assert_eq!(first, Some(said));
}

/// Its bytes are said, and a report always goes out.
#[cfg(target_os = "linux")]
#[test]
fn txt_1_5_a_name_that_is_not_text_is_said_by_its_bytes() {
    use std::os::unix::ffi::OsStringExt;
    let folder = kept();
    let name = OsString::from_vec(b"a\xffb".to_vec());
    fs::write(folder.path("data").join(&name), "").unwrap();
    let made = report(&folder, &["backup", "@copy", "--config", "@nucifraga.toml"]);
    let note = made.notes.items()[0].as_str();
    let said = "This is not of Nucifraga and was not copied: a%FFb.";
    assert_eq!(note, said);
    let source = folder.path("").join(&name).into_os_string();
    let ended = crate::run(&["verify-backup".into(), source], Language::English).unwrap();
    assert!(ended.said.contains("a%FFb"), "{}", ended.said);
}

/// The paths inside a storage are never cut (TXT-1.5).
const OF_A_STORAGE: [&str; 7] = [
    "backup.",
    "nuc_sto_damaged",
    "nuc_sto_key",
    "nuc_sto_unavailable.backing-up",
    "restore.damaged",
    "restore.undone-damaged",
    "verify.",
];

/// With every value at its longest, a report admits every text. What passes 100 characters is cut there, but those paths, what
/// is admitted and the orders.
#[test]
fn txt_1_5_the_longest_text_fits_in_a_report() {
    use super::super::restore::what_is_kept;
    use super::catalogs::catalog;
    use crate::texts::{Catalog, Value};
    let long = |length: usize| Value::Whole("a".repeat(length));
    let configurations = [
        format!("/{}", "a b".repeat(40)),
        "'".repeat(100),
        "a'b".repeat(9),
    ];
    for &language in Language::ALL {
        let texts = catalog(language);
        let read = Catalog::of(language).unwrap();
        let admitted = texts.iter().filter(|(key, _)| {
            let starts = ["admitted.", "argument.", "inside."];
            starts.iter().any(|start| key.starts_with(start))
        });
        let admitted = admitted
            .map(|(_, text)| text.chars().count())
            .max()
            .unwrap();
        for configuration in &configurations {
            let kept = what_is_kept(configuration.as_ref(), Some(u64::MAX));
            let fill = |key: &str| {
                let mut values = kept.clone();
                if !key.starts_with("restore.kept") {
                    let is_whole = OF_A_STORAGE.iter().any(|start| key.starts_with(start));
                    values.retain(|(name, _)| *name != "path");
                    values.push(("path", long(if is_whole { 300 } else { 100 })));
                }
                values.push(("admitted", long(admitted)));
                for part in read.text(key).unwrap().split('{').skip(1) {
                    let name = part.split('}').next().unwrap();
                    if !values.iter().any(|(one, _)| *one == name) {
                        values.push((name.to_owned().leak(), long(100)));
                    }
                }
                read.fill(key, &values).unwrap()
            };
            for (key, _) in &texts {
                let said = match key.strip_suffix(".not_done") {
                    // Both are one text of the report.
                    Some(error) => format!("{} {}", fill(&format!("{error}.happened")), fill(key)),
                    None => fill(key),
                };
                let length = said.chars().count();
                assert!(length <= 500, "{key} in {}: {length}", language.word());
            }
        }
    }
}
