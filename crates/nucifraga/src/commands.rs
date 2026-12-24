//! The commands and how each one is written (DEL-2.3). One of another version is refused with its version (TXT-4.2).

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use nucifraga_contracts::Code;

use crate::answer::{Answer, Fault};
use crate::nearest::nearest;
use crate::texts::Value;
use crate::version::Version;

/// What somebody asks for.
#[derive(Debug)]
pub enum Command {
    /// `check`.
    Check {
        /// The file that comes after `--config`.
        configuration: PathBuf,
    },
}

/// What a report says of a command that is not in the list (OPS-1.3).
pub const UNKNOWN: &str = "unknown";

const CHECK: &str = "check";
const FORM_OF_CHECK: &str = "nucifraga check --config <file> [--json]";
const CONFIGURATION: &str = "--config";
const REPORT: &str = "--json";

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
        let commands = vec![("commands", Value::Whole(CHECK.to_owned()))];
        return Err(refused(UNKNOWN, Code::DelCommand, "none", commands));
    };
    let name = name.to_string_lossy();
    if name == CHECK {
        return read_check(rest);
    }
    let whole = match rest.first() {
        Some(second) => format!("{name} {}", second.to_string_lossy()),
        None => String::new(),
    };
    let later = LATER.iter().find(|(one, _)| *one == name || *one == whole);
    Err(match later {
        Some((command, version)) => comes_later(command, command, *version),
        None => unknown(&name),
    })
}

fn read_check(arguments: &[OsString]) -> Result<Command, Answer> {
    let (connections, version) = CONNECTIONS;
    if arguments.iter().any(|argument| argument == connections) {
        let command = format!("{CHECK} {connections}");
        return Err(comes_later(CHECK, &command, version));
    }
    let mut configuration = None;
    let mut is_report = false;
    let mut left = arguments.iter();
    while let Some(argument) = left.next() {
        if argument == REPORT && !is_report {
            is_report = true;
        } else if argument == CONFIGURATION && configuration.is_none() {
            let file = left.next().filter(|file| !is_option(file));
            configuration = Some(
                file.map(PathBuf::from)
                    .ok_or_else(|| badly_written(CHECK))?,
            );
        } else {
            return Err(badly_written(CHECK));
        }
    }
    let configuration = configuration.ok_or_else(|| badly_written(CHECK))?;
    Ok(Command::Check { configuration })
}

/// What begins with `--` is never a file.
fn is_option(argument: &OsStr) -> bool {
    argument.as_encoded_bytes().starts_with(b"--")
}

fn unknown(name: &str) -> Answer {
    let known = LATER.iter().map(|(later, _)| *later);
    let near = nearest(name, std::iter::once(CHECK).chain(known));
    let near = near.map_or(Value::Nothing, |near| Value::Whole(near.to_owned()));
    let values = vec![
        ("command", Value::Written(name.to_owned())),
        ("near", near),
        ("commands", Value::Whole(CHECK.to_owned())),
    ];
    refused(UNKNOWN, Code::DelCommand, "unknown", values)
}

fn badly_written(command: &'static str) -> Answer {
    let values = vec![
        ("command", Value::Whole(command.to_owned())),
        ("form", Value::Whole(FORM_OF_CHECK.to_owned())),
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
