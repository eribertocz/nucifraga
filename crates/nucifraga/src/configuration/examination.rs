//! Looks at a whole configuration: each key that it has, those that it lacks, and those that do not exist.

use std::path::Path;

use toml::{Table, Value as Written};

use super::document::Document;
use super::files::{self, Content};
use super::forms::Form;
use super::keys::{Admits, KEYS, Key, Need};
use super::lines::Lines;
use super::parts::{Part, SECRET_FILE};
use super::{faults, names};
use crate::answer::{Faults, Note};
use crate::named::find;
use crate::nearest::nearest;
use crate::texts::{Value, shortened};

/// What is found while looking.
pub(super) struct Examination<'a> {
    document: &'a Document,
    pub(super) faults: Faults,
    pub(super) notes: Vec<Note>,
}

impl<'a> Examination<'a> {
    pub(super) fn of(document: &'a Document) -> Self {
        Self {
            document,
            faults: Faults::default(),
            notes: Vec::new(),
        }
    }

    pub(super) fn whole(&mut self) {
        for key in KEYS {
            self.key(key);
        }
        self.unknown_keys("", &self.document.table, &self.document.lines);
    }

    /// One key, whether or not it is there.
    pub(super) fn key(&mut self, key: &Key) {
        let Document { table, lines, .. } = self.document;
        let words = format!("admitted.{}", key.name);
        match find(table, key.name) {
            Some(value) => {
                let written = (value, lines.named(key.name));
                self.value(&words, key.name, key.admits, written);
            }
            None if is_missing(key, table) => {
                self.faults.push(faults::missing(
                    self.document.header(key.name),
                    key.name,
                    &words,
                ));
            }
            None => {}
        }
    }

    /// A value whose name is `at`, with its lines. `words` is the key of the text that says what it admits.
    fn value(&mut self, words: &str, at: &str, admits: Admits, written: (&Written, &Lines)) {
        let (value, lines) = written;
        let is_right = match (admits, value) {
            (Admits::Value(form), value) => form.admits(value),
            (Admits::File(content), Written::String(path)) => {
                let is_complete = Path::new(path).is_absolute();
                if is_complete {
                    self.file(at, content, Path::new(path), lines);
                }
                is_complete
            }
            (Admits::Secret(content), _) => {
                self.secret(at, content, written);
                true
            }
            (Admits::Each(admitted), Written::Table(table)) => {
                for (name, value) in table {
                    let value = (value, lines.part(name));
                    self.value(admitted.words, &inside(at, name), admitted.admits, value);
                }
                true
            }
            (Admits::Table(parts), Written::Table(table)) => {
                self.parts(at, parts, table, lines);
                true
            }
            (Admits::OneOf(parts), Written::Table(table)) => {
                self.parts(at, parts, table, lines);
                let written = parts.iter().filter(|part| table.contains_key(part.name));
                written.count() == 1
            }
            (Admits::Tables(parts), Written::Array(tables)) => {
                for (number, one) in (1_usize..).zip(tables) {
                    let at = format!("{at}[{number}]");
                    let one = (one, lines.item(number));
                    self.value(words, &at, Admits::Table(parts), one);
                }
                !tables.is_empty()
            }
            _ => false,
        };
        if !is_right {
            let line = lines.item(wrong_item(admits, value)).line;
            self.faults
                .push(faults::value(self.document.at(line), at, words));
        }
    }

    fn secret(&mut self, at: &str, content: Content, (value, lines): (&Written, &Lines)) {
        let Written::Table(table) = value else {
            let position = self.document.at(lines.line);
            self.faults.push(faults::secret_as_a_value(position, at));
            return;
        };
        self.parts(at, SECRET_FILE, table, lines);
        let path = table.get("file").and_then(Written::as_str).map(Path::new);
        if let Some(path) = path.filter(|path| path.is_absolute()) {
            self.file(at, content, path, lines.part("file"));
        }
    }

    /// What goes inside a table.
    fn parts(&mut self, at: &str, parts: &'static [Part], table: &Table, lines: &Lines) {
        for Part {
            name,
            need,
            admitted,
        } in parts
        {
            let at = inside(at, name);
            let is_missing = match need {
                Need::Always => true,
                Need::With(other) => table.contains_key(*other),
                _ => false,
            };
            match table.get(*name) {
                Some(value) => {
                    let value = (value, lines.part(name));
                    self.value(admitted.words, &at, admitted.admits, value);
                }
                None if is_missing => {
                    let position = self.document.at(lines.line);
                    self.faults
                        .push(faults::missing(position, &at, admitted.words));
                }
                None => {}
            }
        }
        let known: Vec<&str> = parts.iter().map(|part| part.name).collect();
        for (name, value) in table {
            if !known.contains(&name.as_str()) {
                self.unknown(at, &inside("", name), (value, lines.part(name)), &known);
            }
        }
    }

    /// What is not in the table of keys, inside a group of it.
    fn unknown_keys(&mut self, group: &str, table: &Table, lines: &Lines) {
        let known: Vec<&str> = KEYS.iter().map(|key| key.name).collect();
        for (name, value) in table {
            let at = inside(group, name);
            if known.contains(&at.as_str()) {
                continue;
            }
            let lines = lines.part(name);
            let start = format!("{at}.");
            match value {
                Written::Table(table) if known.iter().any(|key| key.starts_with(&start)) => {
                    self.unknown_keys(&at, table, lines);
                }
                value => self.unknown("", &at, (value, lines), &known),
            }
        }
    }

    /// What does not exist in a group: of a table, each thing that it has inside.
    fn unknown(&mut self, group: &str, name: &str, written: (&Written, &Lines), known: &[&str]) {
        let (value, lines) = written;
        match value {
            Written::Table(table) if !table.is_empty() => {
                for (inner, value) in table {
                    let value = (value, lines.part(inner));
                    self.unknown(group, &inside(name, inner), value, known);
                }
            }
            _ => {
                let near = nearest(name, known.iter().copied());
                let near = near.map(|near| joined(group, near));
                let position = self.document.at(lines.line);
                self.faults
                    .push(faults::unknown(position, &joined(group, name), near));
            }
        }
    }

    fn file(&mut self, at: &str, content: Content, path: &Path, lines: &Lines) {
        if !files::read(path).is_ok_and(|bytes| content.admits(&bytes)) {
            self.faults
                .push(faults::secret_file(self.document.at(lines.line), at));
        } else if content.is_private() && files::others_can_read(path) {
            let key = vec![("key", Value::Written(at.to_owned()))];
            self.notes.push(Note::new("check.note.key-readable", key));
        }
    }
}

/// Of a list of texts, the number of the first one that is not one. 0, if what is wrong is all of it.
fn wrong_item(admits: Admits, value: &Written) -> usize {
    match (admits, value) {
        (Admits::Value(Form::Names), Written::Array(items)) => {
            let wrong = items.iter().position(|item| !Form::Name.admits(item));
            wrong.map_or(0, |before| before.saturating_add(1))
        }
        _ => 0,
    }
}

fn is_missing(key: &Key, table: &Table) -> bool {
    match key.need {
        Need::Always => true,
        Need::InProvider => find(table, names::MODE).and_then(Written::as_str) != Some("local"),
        Need::WithModels => {
            let models = find(table, names::MODELS).and_then(Written::as_array);
            models.is_some_and(|models| !models.is_empty())
        }
        Need::With(_) | Need::Default(_) | Need::Never => false,
    }
}

/// The whole name of what is inside something, which may be nothing. A name is cut here, once: a long one would be
/// copied whole for each thing that is inside it. What it loses would not be shown either.
fn inside(at: &str, name: &str) -> String {
    joined(at, &shortened(&as_written(name)))
}

fn joined(at: &str, name: &str) -> String {
    match at {
        "" => name.to_owned(),
        at => format!("{at}.{name}"),
    }
}

/// A name with anything but letters, numbers, `_` and `-` goes between quotes, as in the file.
fn as_written(name: &str) -> String {
    let is_bare = |one: char| one.is_ascii_alphanumeric() || matches!(one, '_' | '-');
    if !name.is_empty() && name.chars().all(is_bare) {
        name.to_owned()
    } else {
        format!("\"{name}\"")
    }
}
