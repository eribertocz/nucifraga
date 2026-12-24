//! What may be wrong in a configuration: each case of `NUC_DEL_CONFIGURATION`.

use std::path::Path;

use nucifraga_contracts::Code;

use super::Key;
use crate::answer::Fault;
use crate::texts::Value;
use crate::version::Version;

fn fault(case: &str, about: &str, values: Vec<(&'static str, Value)>) -> Fault {
    Fault::new(Code::DelConfiguration, case, about, values)
}

fn written(text: &str) -> Value {
    Value::Written(text.to_owned())
}

/// What a key admits, in words.
fn admitted(key: &Key) -> Value {
    Value::Text(format!("admitted.{}", key.name))
}

pub(super) fn unreadable(file: &Path) -> Fault {
    let file = file.to_string_lossy();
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

pub(super) fn missing(at: &str, key: &Key) -> Fault {
    let values = vec![("key", written(at)), ("admitted", admitted(key))];
    fault("missing", at, values)
}

pub(super) fn value(at: &str, key: &Key) -> Fault {
    let values = vec![("key", written(at)), ("admitted", admitted(key))];
    fault("value", at, values)
}

pub(super) fn secret_as_a_value(at: &str) -> Fault {
    fault("secret-as-a-value", at, vec![("key", written(at))])
}

pub(super) fn secret_file(at: &str) -> Fault {
    fault("secret-file", at, vec![("key", written(at))])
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
