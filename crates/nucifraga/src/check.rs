//! `nucifraga check`: whether the configuration and its secrets are right (DEL-2.2). It only reads.

use std::path::Path;

use crate::answer::{Answer, Note};
use crate::configuration::examine;
use crate::texts::{Language, Value};

/// What it says of a file of configuration, and the language that the file asks for.
pub fn check(file: &Path) -> (Answer, Option<Language>) {
    let examined = examine(file);
    let end = match examined.faults.count() {
        0 => Note::new("check.ok", Vec::new()),
        count => Note::new(
            "check.failed",
            vec![("count", Value::Whole(count.to_string()))],
        ),
    };
    let mut notes = examined.notes;
    notes.push(end);
    let answer = Answer::new("check", examined.faults, notes);
    (answer, examined.language)
}
