//! Looks at a whole configuration: each key that it has, those that it lacks, and those that do not exist.

use std::path::Path;

use toml::{Table, Value as Written};

use super::files::{self, Content};
use super::keys::{Admits, KEYS, Key, Need};
use super::parts::{Part, SECRET_FILE};
use super::{faults, names};
use crate::answer::{Faults, Note};
use crate::named::find;
use crate::nearest::nearest;
use crate::texts::{Value, shortened};

/// What is found while looking.
#[derive(Default)]
pub(super) struct Examination {
    pub(super) faults: Faults,
    pub(super) notes: Vec<Note>,
}

impl Examination {
    pub(super) fn whole(&mut self, table: &Table) {
        for key in KEYS {
            self.key(key, table);
        }
        self.unknown_keys("", table);
    }

    /// One key, whether or not it is there.
    pub(super) fn key(&mut self, key: &Key, table: &Table) {
        let words = format!("admitted.{}", key.name);
        match find(table, key.name) {
            Some(value) => self.value(&words, key.name, key.admits, value),
            None if is_missing(key, table) => {
                self.faults.push(faults::missing(key.name, &words));
            }
            None => {}
        }
    }

    /// A value whose name is `at`. `words` is the key of the text that says what it admits.
    fn value(&mut self, words: &str, at: &str, admits: Admits, value: &Written) {
        let is_right = match (admits, value) {
            (Admits::Value(form), value) => form.admits(value),
            (Admits::File(content), Written::String(path)) => {
                let is_complete = Path::new(path).is_absolute();
                if is_complete {
                    self.file(at, content, Path::new(path));
                }
                is_complete
            }
            (Admits::Secret(content), Written::Table(table)) => {
                self.parts(at, SECRET_FILE, table);
                let path = table.get("file").and_then(Written::as_str).map(Path::new);
                if let Some(path) = path.filter(|path| path.is_absolute()) {
                    self.file(at, content, path);
                }
                true
            }
            (Admits::Secret(_), _) => {
                self.faults.push(faults::secret_as_a_value(at));
                true
            }
            (Admits::Each(admitted), Written::Table(table)) => {
                for (name, value) in table {
                    self.value(admitted.words, &inside(at, name), admitted.admits, value);
                }
                true
            }
            (Admits::Table(parts), Written::Table(table)) => {
                self.parts(at, parts, table);
                true
            }
            (Admits::OneOf(parts), Written::Table(table)) => {
                self.parts(at, parts, table);
                let written = parts.iter().filter(|part| table.contains_key(part.name));
                written.count() == 1
            }
            (Admits::Tables(parts), Written::Array(tables)) => {
                for (number, one) in (1_usize..).zip(tables) {
                    let at = format!("{at}[{number}]");
                    self.value(words, &at, Admits::Table(parts), one);
                }
                !tables.is_empty()
            }
            _ => false,
        };
        if !is_right {
            self.faults.push(faults::value(at, words));
        }
    }

    /// What goes inside a table.
    fn parts(&mut self, at: &str, parts: &'static [Part], table: &Table) {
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
                Some(value) => self.value(admitted.words, &at, admitted.admits, value),
                None if is_missing => self.faults.push(faults::missing(&at, admitted.words)),
                None => {}
            }
        }
        let known: Vec<&str> = parts.iter().map(|part| part.name).collect();
        for (name, value) in table {
            if !known.contains(&name.as_str()) {
                self.unknown(at, &inside("", name), value, &known);
            }
        }
    }

    /// What is not in the table of keys, inside a group of it.
    fn unknown_keys(&mut self, group: &str, table: &Table) {
        let known: Vec<&str> = KEYS.iter().map(|key| key.name).collect();
        for (name, value) in table {
            let at = inside(group, name);
            if known.contains(&at.as_str()) {
                continue;
            }
            let start = format!("{at}.");
            match value {
                Written::Table(table) if known.iter().any(|key| key.starts_with(&start)) => {
                    self.unknown_keys(&at, table);
                }
                value => self.unknown("", &at, value, &known),
            }
        }
    }

    /// What does not exist in a group: of a table, each thing that it has inside.
    fn unknown(&mut self, group: &str, name: &str, value: &Written, known: &[&str]) {
        match value {
            Written::Table(table) if !table.is_empty() => {
                for (inner, value) in table {
                    self.unknown(group, &inside(name, inner), value, known);
                }
            }
            _ => {
                let near = nearest(name, known.iter().copied());
                let near = near.map(|near| joined(group, near));
                self.faults
                    .push(faults::unknown(&joined(group, name), near));
            }
        }
    }

    fn file(&mut self, at: &str, content: Content, path: &Path) {
        if !files::read(path).is_ok_and(|bytes| content.admits(&bytes)) {
            self.faults.push(faults::secret_file(at));
        } else if content.is_private() && files::others_can_read(path) {
            let key = vec![("key", Value::Written(at.to_owned()))];
            self.notes.push(Note::new("check.note.key-readable", key));
        }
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
