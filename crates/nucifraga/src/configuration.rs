//! The file of configuration (CFG-1): what it may say, and what is wrong in one. Nothing here repeats a value that was
//! written in it (TXT-1.2).

mod address;
mod agreement;
mod examination;
mod faults;
mod files;
mod forms;
mod keys;
mod kinds;
mod parts;

use std::path::Path;

use nucifraga_contracts::Word;
use toml::{Table, Value as Written};

use crate::answer::{Fault, Note};
use crate::texts::{Language, Value};
use crate::version::THIS;
use examination::Examination;

pub use files::Content;
pub use forms::{Address, Form};
pub use keys::{Admits, KEYS, Key, Need};
pub use parts::Part;

/// What was found in a file of configuration.
pub struct Examined {
    /// The language that it asks for.
    pub language: Option<Language>,
    /// What has to be corrected.
    pub faults: Vec<Fault>,
    /// What is no fault.
    pub notes: Vec<Note>,
}

/// Reads a file of configuration and the secrets that it names. It changes nothing.
pub fn examine(file: &Path) -> Examined {
    let table = match read(file) {
        Ok(table) => table,
        Err(fault) => {
            return Examined {
                language: None,
                faults: vec![fault],
                notes: Vec::new(),
            };
        }
    };
    let mut examination = Examination::default();
    examination.whole(&table);
    let mut faults = examination.faults;
    faults.extend(agreement::check(&table));
    let mut notes = notes(&table);
    notes.extend(examination.notes);
    Examined {
        language: language(&table),
        faults,
        notes,
    }
}

fn read(file: &Path) -> Result<Table, Fault> {
    let bytes = files::read(file).map_err(|_| faults::unreadable(file))?;
    let line = |before: usize| {
        let ends = bytes.iter().take(before).filter(|byte| **byte == b'\n');
        faults::form(ends.count().saturating_add(1))
    };
    let text = std::str::from_utf8(&bytes).map_err(|error| line(error.valid_up_to()))?;
    text.parse().map_err(|error: toml::de::Error| {
        // The error itself is not said: it repeats the line.
        line(error.span().map_or(0, |place| place.start))
    })
}

/// The value of a key, by its whole name.
fn find<'a>(table: &'a Table, name: &str) -> Option<&'a Written> {
    let mut names = name.split('.');
    let first = names.next().and_then(|name| table.get(name));
    let found = names.try_fold(first, |inside, name| Some(inside?.get(name)));
    found.flatten()
}

fn language(table: &Table) -> Option<Language> {
    let word = find(table, "language")?.as_str()?;
    let known = Language::ALL.iter().find(|one| one.word() == word);
    known.copied()
}

fn notes(table: &Table) -> Vec<Note> {
    let is_written = |key: &&Key| find(table, key.name).is_some();
    let without_effect = KEYS
        .iter()
        .filter(|key| key.since > THIS)
        .filter(is_written);
    let mut notes: Vec<Note> = without_effect
        .map(|key| {
            let later = Value::Whole(key.since.to_string());
            let key = Value::Whole(key.name.to_owned());
            Note::new("check.note.no-effect", vec![("key", key), ("later", later)])
        })
        .collect();
    for (group, note) in [
        ("time_zone", "check.note.time-zone"),
        ("modules.", "check.note.no-modules"),
        ("audit.outside_copy", "check.note.no-outside-copy"),
    ] {
        let mut keys = KEYS.iter().filter(|key| key.name.starts_with(group));
        if !keys.any(|key| is_written(&key)) {
            notes.push(Note::new(note, Vec::new()));
        }
    }
    notes
}
