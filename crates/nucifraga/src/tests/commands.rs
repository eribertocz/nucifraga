use std::ffi::OsString;

use nucifraga_contracts::Shape;
use nucifraga_contracts::types::report_1::Report;

use super::folder::{Folder, REQUIRED, with};
use super::specification::{page, quoted, section};
use crate::Ended;
use crate::texts::Language;
use crate::version::{THIS, Version};

fn run(arguments: &[&str]) -> Ended {
    let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
    crate::run(&arguments, Language::English).unwrap()
}

/// The same with `--json`, read as its contract says.
fn report(arguments: &[&str]) -> Report {
    let ended = run(&[arguments, &["--json"]].concat());
    let report = Report::read(ended.said.as_bytes()).unwrap();
    assert_eq!(report.exit_code.get(), i64::from(ended.exit));
    report
}

/// Of a path, also in a file that is not read and in a folder that is not written (TXT-1.5).
#[test]
fn txt_1_5_a_space_at_the_beginning_of_a_path_is_seen_in_each_command() {
    let shown = "U+0020not-there/a";
    for command in [
        ["check", "--config", " not-there/a"].as_slice(),
        &["keys", "new", " not-there/a"],
    ] {
        let report = report(command);
        let finding = &report.findings.items()[0];
        assert_eq!(finding.about.as_str(), shown, "{command:?}");
        assert!(finding.message.as_str().contains(shown), "{finding:?}");
    }
}

const FORM: &str = "nucifraga check --config <file> [--json]";
const COMMANDS: &str =
    "serve, check, probe, version, keys new, keys change, backup, verify-backup, restore";

fn version(text: &str) -> Version {
    let (major, minor) = text.split_once('.').unwrap();
    Version(major.parse().unwrap(), minor.parse().unwrap())
}

/// The versions of TXT-4.2, as the page writes them: names, then their version.
fn later(page: &str) -> Vec<(String, Version)> {
    let rule = section(page, "- **TXT-4.2.** ", "\n");
    let (_, list) = rule.split_once("`NUC_DEL_COMMAND_LATER`: ").unwrap();
    let list = list.replace(". And ", "; ");
    let mut later = Vec::new();
    for group in list.trim_end_matches('.').split("; ") {
        let (names, since) = group.rsplit_once(", ").unwrap();
        for name in quoted(names) {
            later.push((name.to_owned(), version(since)));
        }
    }
    later
}

/// The version that is being built: the last one of which the page has texts, `**From 0.2,**`, or this one.
fn being_built(page: &str, this: Version) -> Version {
    let versions = page.lines().filter_map(|line| {
        let (since, _) = line.strip_prefix("**From ")?.split_once(",**")?;
        Some(version(since))
    });
    versions.fold(this, Version::max)
}

/// That of the program, once the list of changes has it: from then on nothing of it may be missing.
fn finished(changes: &str) -> Option<Version> {
    let title = format!("\n## {}\n", env!("CARGO_PKG_VERSION"));
    changes.contains(&title).then_some(THIS)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Place {
    /// The program refuses it, with its version.
    Later,
    /// The program has it already.
    Here,
}

/// Whether a command of this version may be there while another one is built.
fn is_right(place: Place, since: Version, built: Version, finished: Option<Version>) -> bool {
    match place {
        Place::Later => finished.is_none_or(|finished| since > finished),
        Place::Here => since <= built,
    }
}

/// What the program does with a command that TXT-4.2 names.
fn place(command: &str, words: &[&str], since: Version) -> Place {
    let ended = run(words);
    if !ended.said.starts_with("NUC_DEL_COMMAND_LATER ") {
        assert!(!ended.said.contains("does not exist"), "{}", ended.said);
        return Place::Here;
    }
    assert_eq!(ended.exit, 2);
    let this = env!("CARGO_PKG_VERSION");
    assert_eq!(
        ended.said,
        format!(
            "NUC_DEL_COMMAND_LATER {command} is not in this version, {this}. Nothing was done. It comes in version {since}.\n"
        )
    );
    Place::Later
}

#[test]
fn txt_4_2_each_command_of_later_is_refused_naming_its_version() {
    let page = page("spec/reference/texts.md");
    let finished = finished(&self::page("CHANGELOG.md"));
    let built = being_built(&page, THIS);
    let later = later(&page);
    assert_eq!(later.len(), 13);
    for (command, since) in &later {
        let words: Vec<&str> = command.split(' ').collect();
        let place = place(command, &words, *since);
        assert!(
            is_right(place, *since, built, finished),
            "{command}: {place:?}"
        );
        if place == Place::Later {
            let report = report(&words);
            let known = command.split(" --").next().unwrap();
            assert_eq!(report.command.as_str(), known);
            assert_eq!(report.findings.items()[0].about.as_str(), "");
        }
    }
    // The same with what goes after it.
    for (command, words) in [
        (
            "check --connections",
            &["check", "--config", "a.toml", "--connections"][..],
        ),
        ("enroll", &["enroll", "--link", "--config", "a"]),
    ] {
        let (_, since) = later.iter().find(|(one, _)| one == command).unwrap();
        let place = place(command, words, *since);
        assert!(
            is_right(place, *since, built, finished),
            "{command}: {place:?}"
        );
    }
}

#[test]
fn txt_4_2_a_command_may_be_there_while_its_version_is_built() {
    let (this, next, other) = (Version(0, 1), Version(0, 2), Version(0, 3));
    for (page, built) in [
        ("One.\n", this),
        ("One.\n\n**From 0.2,** these:\n", next),
        ("**From 0.10,** a\n**From 0.9,** b\n", Version(0, 10)),
    ] {
        assert_eq!(being_built(page, this), built, "{page}");
    }
    for (place, since, built, finished, expected) in [
        (Place::Later, next, next, Some(this), true),
        (Place::Here, next, next, Some(this), true),
        (Place::Later, other, next, Some(this), true),
        (Place::Here, other, next, Some(this), false),
        (Place::Here, next, this, Some(this), false),
        (Place::Later, next, next, None, true),
        // Once it is finished, none of it is missing, nor of those before.
        (Place::Later, next, next, Some(next), false),
        (Place::Later, next, other, Some(other), false),
        (Place::Here, next, next, Some(next), true),
        (Place::Later, other, next, Some(next), true),
    ] {
        assert_eq!(
            is_right(place, since, built, finished),
            expected,
            "{place:?}, {since}, {built}, {finished:?}"
        );
    }
    assert_eq!(finished("# Changes\n\n## Unreleased\n"), None);
}

#[test]
fn del_2_3_a_command_outside_the_list_is_refused() {
    for (words, command, near) in [
        (&["chek"][..], "chek", "Did you mean check? "),
        (&["enrol"], "enrol", "Did you mean enroll? "),
        (&["export", "all"], "export", ""),
        (&["audit"], "audit", ""),
        (&["keys"], "keys", ""),
        (&["keys", "chang"], "keys", ""),
        (&["--json"], "--json", ""),
        (&[""], "", ""),
    ] {
        let ended = run(words);
        assert_eq!(ended.exit, 2);
        assert_eq!(
            ended.said,
            format!(
                "NUC_DEL_COMMAND The command {command} does not exist. Nothing was done. {near}These are the commands: {COMMANDS}.\n"
            )
        );
        assert_eq!(report(&["chek"]).command.as_str(), "unknown");
    }
}

#[test]
fn del_2_3_a_command_that_is_badly_written_shows_its_form() {
    for words in [
        &["check"][..],
        &["check", "--config"],
        &["check", "a.toml"],
        &["check", "--config=a.toml"],
        &["check", "--config", "a", "--config", "b"],
        &["check", "--config", "a", "b"],
        &["check", "--config", "a", "--json", "--json"],
        &["check", "--other", "--config", "a"],
        &["check", "--config", "--other"],
        &["check", "--config", "--json"],
        &["check", "--config", "a", "--with-damage"],
    ] {
        let ended = run(words);
        assert_eq!(ended.exit, 2, "{words:?}");
        let said = "The command check is not written that way. Nothing was done.";
        if words.contains(&"--json") {
            assert!(ended.said.starts_with('{'));
        } else {
            let expected = format!("NUC_DEL_COMMAND {said} Write it like this: {FORM}.\n");
            assert_eq!(ended.said, expected);
        }
    }
}

#[test]
fn del_2_3_without_a_command_it_shows_the_commands() {
    let ended = run(&[]);
    assert_eq!(ended.exit, 2);
    let said = "No command was given. Nothing was done. These are the commands: ";
    assert_eq!(ended.said, format!("NUC_DEL_COMMAND {said}{COMMANDS}.\n"));
}

#[test]
fn del_2_3_the_texts_are_in_the_language_of_the_configuration() {
    let folder = Folder::new();
    let said = |configuration: &str, system: Language| {
        let file = folder.configured(configuration);
        let arguments = ["check".into(), "--config".into(), file.into_os_string()];
        crate::run(&arguments, system).unwrap().said
    };
    let spanish = "La configuración está bien. No se inició nada.\n";
    let english = "The configuration is right. Nothing was started.\n";
    let of = |language: &str| with("", &format!("language = \"{language}\""));
    assert!(said(&of("es"), Language::English).ends_with(spanish));
    assert!(said(&of("en"), Language::Spanish).ends_with(english));
    assert!(said(REQUIRED, Language::Spanish).ends_with(spanish));
    assert!(said(&of("fr"), Language::Spanish).contains("el valor de language no es válido."));
    assert!(said("=", Language::Spanish).contains(", línea 1: esto no es TOML válido."));
}

#[test]
fn txt_1_5_what_is_very_long_or_has_signs_of_control_still_gives_a_valid_report() {
    let folder = Folder::new();
    let long = "a\u{1b}\u{7f}".repeat(3_334);
    assert!(long.chars().count() > 10_000);
    let command = report(&[&long]);
    let path = report(&["check", "--config", &long]);
    let named = with(
        "",
        &format!("{} = 1", toml::Value::String("a\u{1b}".repeat(5_000))),
    );
    let file = folder.configured(&named);
    let key = report(&["check", "--config", file.to_str().unwrap()]);
    for (report, about) in [(command, 0), (path, 100), (key, 100)] {
        let finding = &report.findings.items()[0];
        assert_eq!(finding.about.as_str().chars().count(), about);
        assert!(
            finding.message.as_str().contains("aU+001B") && finding.message.as_str().contains('…')
        );
        assert!(!finding.message.as_str().contains(char::is_control));
    }
}

#[test]
fn txt_1_1_the_report_of_check_has_its_notes_and_its_end() {
    let folder = Folder::new();
    let file = folder.configured(REQUIRED);
    let report = report(&["check", "--config", file.to_str().unwrap()]);
    assert_eq!(report.command.as_str(), "check");
    assert_eq!(report.version.as_str(), env!("CARGO_PKG_VERSION"));
    assert_eq!(report.exit_code.get(), 0);
    assert!(report.findings.items().is_empty());
    let last = report.notes.items().last().unwrap();
    assert_eq!(
        last.as_str(),
        "The configuration is right. Nothing was started."
    );
}

#[test]
fn del_2_3_the_commands_of_keys_that_are_badly_written_show_their_form() {
    let new = "nucifraga keys new <directory> [--json]";
    let change = "nucifraga keys change <new key file> [--with-damage] --config <file> [--json]";
    for (words, form) in [
        (&["new"][..], new),
        (&["new", "a", "b"], new),
        (&["new", "a", "--config", "b"], new),
        (&["new", "a", "--with-damage"], new),
        (&["new", "--a"], new),
        (&["change"], change),
        (&["change", "a"], change),
        (&["change", "--config", "a"], change),
        (&["change", "a", "--config"], change),
        (&["change", "a", "--config", "--with-damage"], change),
        (
            &[
                "change",
                "a",
                "--config",
                "b",
                "--with-damage",
                "--with-damage",
            ],
            change,
        ),
    ] {
        let words = [&["keys"], words].concat();
        let ended = run(&words);
        assert_eq!(ended.exit, 2, "{words:?}");
        let command = words[..2].join(" ");
        let expected = format!(
            "NUC_DEL_COMMAND The command {command} is not written that way. Nothing was done. Write it like this: {form}.\n"
        );
        assert_eq!(ended.said, expected);
        assert_eq!(report(&words).command.as_str(), command);
    }
}

#[test]
fn del_2_3_the_commands_of_backups_that_are_badly_written_show_their_form() {
    let backup = "nucifraga backup <destination> [--with-damage] --config <file> [--json]";
    let verify = "nucifraga verify-backup <source> [--json]";
    let restore = "nucifraga restore (<source> [--to <directory> | --again] | --undo | --keep) --config <file> [--json]";
    let with_a_file = ["--config", "f"];
    for (words, form) in [
        (&["backup"][..], backup),
        (&["backup", "a"], backup),
        (&["backup", "--config", "f"], backup),
        (&["backup", "a", "b", "--config", "f"], backup),
        (&["backup", "a", "--again", "--config", "f"], backup),
        (&["backup", "a", "--to", "b", "--config", "f"], backup),
        (&["verify-backup"], verify),
        (&["verify-backup", "a", "--config", "f"], verify),
        (&["verify-backup", "a", "--with-damage"], verify),
        (&["restore"], restore),
        (&["restore", "a"], restore),
        (&["restore", "--config", "f"], restore),
        (&["restore", "a", "--undo", "--config", "f"], restore),
        (&["restore", "a", "--keep", "--config", "f"], restore),
        (&["restore", "a", "--to", "--config", "f"], restore),
        (
            &["restore", "a", "--to", "b", "--again", "--config", "f"],
            restore,
        ),
        (&["restore", "--to", "b", "--config", "f"], restore),
        (&["restore", "--undo", "--keep", "--config", "f"], restore),
        (&["restore", "--undo", "--undo", "--config", "f"], restore),
        (&["restore", "--again", "--config", "f"], restore),
        (&["restore", "a", "--with-damage", "--config", "f"], restore),
        (
            &["keys", "new", "a", "--keep"],
            "nucifraga keys new <directory> [--json]",
        ),
    ] {
        let ended = run(words);
        assert_eq!(ended.exit, 2, "{words:?}");
        let end = format!("Write it like this: {form}.\n");
        assert!(ended.said.ends_with(&end), "{words:?}: {}", ended.said);
    }
    // Those that are right go on, and find no file.
    for words in [
        &["backup", "a"][..],
        &["backup", "a", "--with-damage"],
        &["restore", "a"],
        &["restore", "a", "--again"],
        &["restore", "--again", "a"],
        &["restore", "a", "--to", "b"],
        &["restore", "--undo"],
        &["restore", "--keep"],
    ] {
        let words = [words, &with_a_file].concat();
        let ended = run(&words);
        assert_eq!(ended.exit, 3, "{words:?}: {}", ended.said);
        assert_eq!(report(&words).command.as_str(), words[0]);
    }
}
