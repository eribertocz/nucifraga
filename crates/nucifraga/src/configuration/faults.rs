//! What may be wrong in a configuration: each case of `NUC_DEL_CONFIGURATION`.

use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_store::shown_name;

use crate::answer::{Fault, Faults};
use crate::texts::Value;
use crate::version::Version;

fn fault(case: &str, about: &str, values: Vec<(&'static str, Value)>) -> Fault {
    Fault::new(Code::DelConfiguration, case, about, values)
}

fn written(text: &str) -> Value {
    Value::Written(text.to_owned())
}

pub(crate) fn unreadable(file: &Path) -> Fault {
    let file = shown_name(file.as_os_str());
    fault("unreadable", &file, vec![("file", written(&file))])
}

pub(super) fn form(line: usize) -> Fault {
    let number = Value::Whole(line.to_string());
    fault("form", &format!("line {line}"), vec![("line", number)])
}

pub(super) fn unknown(at: &str, near: Option<String>) -> Fault {
    let near = near.map_or(Value::Nothing, Value::Written);
    fault(
        "unknown-key",
        at,
        vec![("key", written(at)), ("near", near)],
    )
}

/// `words` is the key of the text that says what it admits.
pub(super) fn missing(at: &str, words: &str) -> Fault {
    fault("missing", at, admitted(at, words))
}

/// The same.
pub(super) fn value(at: &str, words: &str) -> Fault {
    fault("value", at, admitted(at, words))
}

fn admitted(at: &str, words: &str) -> Vec<(&'static str, Value)> {
    let words = Value::Text(words.to_owned());
    vec![("key", written(at)), ("admitted", words)]
}

pub(super) fn secret_as_a_value(at: &str) -> Fault {
    fault("secret-as-a-value", at, vec![("key", written(at))])
}

pub(crate) fn secret_file(at: &str) -> Fault {
    fault("secret-file", at, vec![("key", written(at))])
}

/// The faults without those that say that a file of this key is missing or is not one.
pub(super) fn without_file_of(faults: &Faults, at: &str) -> Faults {
    let ignored = [secret_file(at), missing(at, &format!("admitted.{at}"))];
    faults.without(&ignored)
}

pub(super) fn network_disk(at: &str) -> Fault {
    fault("network-disk", at, vec![("key", written(at))])
}

/// `reason` is one of the texts `together.…`.
pub(super) fn together(at: &str, other: &str, reason: &str) -> Fault {
    let reason = Value::Text(format!("together.{reason}"));
    let values = vec![
        ("key", written(at)),
        ("other", written(other)),
        ("reason", reason),
    ];
    fault("together", at, values)
}

pub(super) fn later(at: &str, other: &str, later: Version) -> Fault {
    let values = vec![
        ("key", written(at)),
        ("other", written(other)),
        (
            "version",
            Value::Whole(env!("CARGO_PKG_VERSION").to_owned()),
        ),
        ("later", Value::Whole(later.to_string())),
    ];
    fault("later", at, values)
}
