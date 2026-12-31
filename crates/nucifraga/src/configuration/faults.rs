//! What may be wrong in a configuration: each case of `NUC_DEL_CONFIGURATION`.

use std::path::Path;

use nucifraga_contracts::Code;

use super::document::{Document, Position};
use crate::answer::{Fault, Faults};
use crate::storage::shown;
use crate::texts::Value;
use crate::version::Version;

fn fault(case: &str, about: &str, values: Vec<(&'static str, Value)>) -> Fault {
    Fault::new(Code::DelConfiguration, case, about, values)
}

/// A fault that is somewhere in the file (CFG-1.5).
fn located(
    position: Position,
    case: &str,
    about: &str,
    mut values: Vec<(&'static str, Value)>,
) -> Fault {
    values.push(("file", Value::Written(position.file)));
    values.push(("line", Value::Whole(position.line.to_string())));
    fault(case, about, values)
}

fn written(text: &str) -> Value {
    Value::Written(text.to_owned())
}

pub(crate) fn unreadable(file: &Path) -> Fault {
    let file = shown(file);
    fault("unreadable", &file, vec![("file", written(&file))])
}

pub(super) fn form(position: Position) -> Fault {
    let about = format!("line {}", position.line);
    located(position, "form", &about, Vec::new())
}

pub(super) fn unknown(position: Position, at: &str, near: Option<String>) -> Fault {
    let near = near.map_or(Value::Nothing, Value::Written);
    let values = vec![("key", written(at)), ("near", near)];
    located(position, "unknown-key", at, values)
}

/// `words` is the key of the text that says what it admits.
pub(super) fn missing(position: Position, at: &str, words: &str) -> Fault {
    located(position, "missing", at, admitted(at, words))
}

/// The same.
pub(super) fn value(position: Position, at: &str, words: &str) -> Fault {
    located(position, "value", at, admitted(at, words))
}

fn admitted(at: &str, words: &str) -> Vec<(&'static str, Value)> {
    let words = Value::Text(words.to_owned());
    vec![("key", written(at)), ("admitted", words)]
}

pub(super) fn secret_as_a_value(position: Position, at: &str) -> Fault {
    located(
        position,
        "secret-as-a-value",
        at,
        vec![("key", written(at))],
    )
}

pub(super) fn secret_file(position: Position, at: &str) -> Fault {
    located(position, "secret-file", at, vec![("key", written(at))])
}

/// The faults without those that say that a file of this key is missing or is not one.
pub(super) fn without_file_of(document: &Document, faults: &Faults, at: &str) -> Faults {
    let ignored = [
        secret_file(document.position_of_file(at), at),
        missing(document.header(at), at, &format!("admitted.{at}")),
    ];
    faults.without(&ignored)
}

pub(super) fn network_disk(position: Position, at: &str) -> Fault {
    located(position, "network-disk", at, vec![("key", written(at))])
}

/// `reason` is one of the texts `together.…`.
pub(super) fn together(position: Position, at: &str, other: &str, reason: &str) -> Fault {
    let reason = Value::Text(format!("together.{reason}"));
    let values = vec![
        ("key", written(at)),
        ("other", written(other)),
        ("reason", reason),
    ];
    located(position, "together", at, values)
}

pub(super) fn later(position: Position, at: &str, other: &str, later: Version) -> Fault {
    let values = vec![
        ("key", written(at)),
        ("other", written(other)),
        (
            "version",
            Value::Whole(env!("CARGO_PKG_VERSION").to_owned()),
        ),
        ("later", Value::Whole(later.to_string())),
    ];
    located(position, "later", at, values)
}
