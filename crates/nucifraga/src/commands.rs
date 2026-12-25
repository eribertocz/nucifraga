//! The commands and how each one is written (DEL-2.3). One of another version is refused with its version (TXT-4.2).

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use nucifraga_contracts::Code;
use nucifraga_store::{Damage, Kept, shown_name};

use crate::answer::{Answer, Fault};
use crate::nearest::nearest;
use crate::texts::Value;
use crate::version::Version;

/// What somebody asks for.
#[derive(Debug)]
pub enum Command {
    /// `serve`.
    Serve {
        /// The file that comes after `--config`.
        configuration: PathBuf,
    },
    /// `check`.
    Check {
        /// The file that comes after `--config`.
        configuration: PathBuf,
    },
    /// `probe`.
    Probe {
        /// The file that comes after `--config`.
        configuration: PathBuf,
    },
    /// `version`.
    Version,
    /// `keys new`.
    KeysNew {
        /// Where the files are made.
        folder: PathBuf,
    },
    /// `keys change`.
    KeysChange {
        /// The file that comes after `--config`.
        configuration: PathBuf,
        /// That of the new key.
        file: PathBuf,
        /// What `--with-damage` says.
        damage: Damage,
    },
    /// `backup`.
    Backup {
        /// The file that comes after `--config`.
        configuration: PathBuf,
        /// Where it is made.
        destination: PathBuf,
        /// What `--with-damage` says.
        damage: Damage,
    },
    /// `verify-backup`.
    VerifyBackup {
        /// The folder of the backup.
        source: PathBuf,
    },
    /// `restore`.
    Restore {
        /// The file that comes after `--config`.
        configuration: PathBuf,
        /// What of it.
        order: Order,
    },
}

/// What is asked of `restore`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Order {
    /// That a backup takes the place of the storage.
    From {
        /// The folder of the backup.
        source: PathBuf,
        /// What `--again` says.
        kept: Kept,
    },
    /// That it goes to another directory.
    Apart {
        /// The folder of the backup.
        source: PathBuf,
        /// What comes after `--to`.
        directory: PathBuf,
    },
    /// `--undo`.
    Undo,
    /// `--keep`.
    Keep,
}

/// What a report says of a command that is not in the list (OPS-1.3).
pub const UNKNOWN: &str = "unknown";

pub(crate) const SERVE: &str = "serve";
const CHECK: &str = "check";
pub(crate) const PROBE: &str = "probe";
pub(crate) const VERSION: &str = "version";
pub(crate) const KEYS_NEW: &str = "keys new";
pub(crate) const KEYS_CHANGE: &str = "keys change";
pub(crate) const BACKUP: &str = "backup";
pub(crate) const VERIFY_BACKUP: &str = "verify-backup";
pub(crate) const RESTORE: &str = "restore";

/// Those of this version, with what goes after each one.
const KNOWN: [(&str, &str); 9] = [
    (SERVE, WITH_A_FILE),
    (CHECK, WITH_A_FILE),
    (PROBE, WITH_A_FILE),
    (VERSION, "[--json]"),
    (KEYS_NEW, "<directory> [--json]"),
    (
        KEYS_CHANGE,
        "<new key file> [--with-damage] --config <file> [--json]",
    ),
    (
        BACKUP,
        "<destination> [--with-damage] --config <file> [--json]",
    ),
    (VERIFY_BACKUP, "<source> [--json]"),
    (
        RESTORE,
        "(<source> [--to <directory> | --again] | --undo | --keep) --config <file> [--json]",
    ),
];

const WITH_A_FILE: &str = "--config <file> [--json]";

pub(crate) const CONFIGURATION: &str = "--config";
const REPORT: &str = "--json";
const WITH_DAMAGE: &str = "--with-damage";
const TO: &str = "--to";
const AGAIN: &str = "--again";
pub(crate) const UNDO: &str = "--undo";
pub(crate) const KEEP: &str = "--keep";

/// Those of which `restore` admits one.
const OF_RESTORE: [&str; 3] = [AGAIN, UNDO, KEEP];

/// An option of `check` that comes later, too.
const CONNECTIONS: (&str, Version) = ("--connections", Version(0, 2));

/// Those that come later, with their version.
const LATER: [(&str, Version); 12] = [
    ("audit verify", Version(0, 2)),
    ("enroll", Version(0, 3)),
    ("brake", Version(0, 3)),
    ("sessions", Version(0, 3)),
    ("aliases", Version(0, 3)),
    ("persons", Version(0, 3)),
    ("support", Version(0, 3)),
    ("withdraw", Version(0, 3)),
    ("verify-authority", Version(0, 3)),
    ("replay", Version(0, 4)),
    ("recalculate", Version(0, 6)),
    ("exam", Version(0, 7)),
];

/// Whether the answer goes in a report: `--json` goes anywhere after the command.
pub fn asks_for_a_report(arguments: &[OsString]) -> bool {
    arguments.iter().skip(1).any(|argument| argument == REPORT)
}

/// Reads the arguments of the program, without its name.
///
/// # Errors
///
/// They are not a command of this version: here is what is answered.
pub fn read(arguments: &[OsString]) -> Result<Command, Answer> {
    let Some((name, rest)) = arguments.split_first() else {
        let commands = vec![("commands", all_commands())];
        return Err(refused(UNKNOWN, Code::DelCommand, "none", commands));
    };
    let name = shown_name(name);
    let whole = match rest.first() {
        Some(second) => format!("{name} {}", shown_name(second)),
        None => String::new(),
    };
    let (connections, version) = CONNECTIONS;
    if name == CHECK && rest.iter().any(|argument| argument == connections) {
        let command = format!("{CHECK} {connections}");
        return Err(comes_later(CHECK, &command, version));
    }
    if let Some((command, after)) = KNOWN.iter().find(|(one, _)| *one == name || *one == whole) {
        let words = command.split(' ').count();
        let written = Written::read(arguments.iter().skip(words));
        let admitted = written.and_then(|written| written.command(command));
        return admitted.ok_or_else(|| badly_written(command, after));
    }
    let later = LATER.iter().find(|(one, _)| *one == name || *one == whole);
    Err(match later {
        Some((command, version)) => comes_later(command, command, *version),
        None => unknown(&name),
    })
}

/// What goes after the name of a command, each thing once.
#[derive(Default)]
struct Written {
    configuration: Option<PathBuf>,
    place: Option<PathBuf>,
    damage: Option<Damage>,
    to: Option<PathBuf>,
    of_restore: Option<&'static str>,
    is_report: bool,
}

impl Written {
    /// Nothing, if there is something that no command admits.
    fn read<'a>(mut arguments: impl Iterator<Item = &'a OsString>) -> Option<Self> {
        let mut written = Self::default();
        while let Some(argument) = arguments.next() {
            if argument == REPORT && !written.is_report {
                written.is_report = true;
            } else if argument == WITH_DAMAGE && written.damage.is_none() {
                written.damage = Some(Damage::Stays);
            } else if argument == CONFIGURATION && written.configuration.is_none() {
                let file = arguments.next().filter(|file| !is_option(file))?;
                written.configuration = Some(file.into());
            } else if argument == TO && written.to.is_none() {
                let directory = arguments.next().filter(|file| !is_option(file))?;
                written.to = Some(directory.into());
            } else if let Some(option) = OF_RESTORE.iter().find(|one| argument == **one)
                && written.of_restore.is_none()
            {
                written.of_restore = Some(option);
            } else if !is_option(argument) && written.place.is_none() {
                written.place = Some(argument.into());
            } else {
                return None;
            }
        }
        Some(written)
    }

    /// Nothing, if this command needs something that is not there, or does not admit something that is.
    fn command(self, name: &str) -> Option<Command> {
        if name == RESTORE {
            return self.restore();
        }
        if self.to.is_some() || self.of_restore.is_some() {
            return None;
        }
        match (name, self.place, self.configuration, self.damage) {
            (SERVE, None, Some(configuration), None) => Some(Command::Serve { configuration }),
            (CHECK, None, Some(configuration), None) => Some(Command::Check { configuration }),
            (PROBE, None, Some(configuration), None) => Some(Command::Probe { configuration }),
            (VERSION, None, None, None) => Some(Command::Version),
            (KEYS_NEW, Some(folder), None, None) => Some(Command::KeysNew { folder }),
            (KEYS_CHANGE, Some(file), Some(configuration), damage) => Some(Command::KeysChange {
                configuration,
                file,
                damage: damage.unwrap_or(Damage::Stops),
            }),
            (BACKUP, Some(destination), Some(configuration), damage) => Some(Command::Backup {
                configuration,
                destination,
                damage: damage.unwrap_or(Damage::Stops),
            }),
            (VERIFY_BACKUP, Some(source), None, None) => Some(Command::VerifyBackup { source }),
            _ => None,
        }
    }

    fn restore(self) -> Option<Command> {
        let configuration = self.configuration?;
        let order = match (self.place, self.to, self.of_restore, self.damage) {
            (Some(source), None, None, None) => Order::From {
                source,
                kept: Kept::Prevents,
            },
            (Some(source), None, Some(AGAIN), None) => Order::From {
                source,
                kept: Kept::Stays,
            },
            (Some(source), Some(directory), None, None) => Order::Apart { source, directory },
            (None, None, Some(UNDO), None) => Order::Undo,
            (None, None, Some(KEEP), None) => Order::Keep,
            _ => return None,
        };
        Some(Command::Restore {
            configuration,
            order,
        })
    }
}

/// What begins with `--` is never a file.
fn is_option(argument: &OsStr) -> bool {
    argument.as_encoded_bytes().starts_with(b"--")
}

fn unknown(name: &str) -> Answer {
    let known = LATER.iter().map(|(later, _)| *later);
    let near = nearest(name, KNOWN.iter().map(|(one, _)| *one).chain(known));
    let near = near.map_or(Value::Nothing, |near| Value::Whole(near.to_owned()));
    let values = vec![
        ("command", Value::Written(name.to_owned())),
        ("near", near),
        ("commands", all_commands()),
    ];
    refused(UNKNOWN, Code::DelCommand, "unknown", values)
}

fn all_commands() -> Value {
    Value::Whole(KNOWN.map(|(command, _)| command).join(", "))
}

fn badly_written(command: &'static str, after: &str) -> Answer {
    let values = vec![
        ("command", Value::Whole(command.to_owned())),
        ("form", Value::Whole(format!("nucifraga {command} {after}"))),
    ];
    refused(command, Code::DelCommand, "form", values)
}

/// `command` is the one of the list, and `written` what is said of it.
fn comes_later(command: &'static str, written: &str, later: Version) -> Answer {
    let values = vec![
        ("command", Value::Whole(written.to_owned())),
        (
            "version",
            Value::Whole(env!("CARGO_PKG_VERSION").to_owned()),
        ),
        ("later", Value::Whole(later.to_string())),
    ];
    refused(command, Code::DelCommandLater, "", values)
}

fn refused(
    command: &'static str,
    code: Code,
    case: &str,
    values: Vec<(&'static str, Value)>,
) -> Answer {
    Answer::new(
        command,
        Fault::new(code, case, "", values).into(),
        Vec::new(),
    )
}
