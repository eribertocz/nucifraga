//! Looks at a whole configuration: each key that it has, those that it lacks, and those that do not exist.

use std::path::Path;

use toml::{Table, Value as Written};

use super::files::{self, Content};
use super::keys::{Admits, KEYS, Key, Need};
use super::parts::{FILE, Part, ROLES};
use super::{faults, find};
use crate::answer::{Fault, Note};
use crate::nearest::nearest;
use crate::texts::Value;

/// What is found while looking.
#[derive(Default)]
pub(super) struct Examination {
    pub(super) faults: Vec<Fault>,
    pub(super) notes: Vec<Note>,
}

impl Examination {
    pub(super) fn whole(&mut self, table: &Table) {
        for key in KEYS {
            match find(table, key.name) {
                Some(value) => self.value(key, key.name, key.admits, value),
                None if is_missing(key, table) => self.faults.push(faults::missing(key.name, key)),
                None => {}
            }
        }
        self.unknown_keys(table);
    }

    /// A value, whose name is `at`, inside a key or the key itself.
    fn value(&mut self, key: &Key, at: &str, admits: Admits, value: &Written) {
        let is_right = match (admits, value) {
            (Admits::Value(form), value) => form.admits(value),
            (Admits::File(content), Written::String(path)) => {
                self.file(at, content, path);
                true
            }
            (Admits::Secret(content), Written::Table(table)) => {
                self.parts(key, at, FILE, table);
                if let Some(path) = table.get("file").and_then(Written::as_str) {
                    self.file(at, content, path);
                }
                true
            }
            (Admits::Secret(_), _) => {
                self.faults.push(faults::secret_as_a_value(at));
                true
            }
            (Admits::Roles, Written::Table(groups)) => {
                for (group, role) in groups {
                    let at = inside(at, group);
                    self.value(key, &at, Admits::Value(ROLES), role);
                }
                true
            }
            (Admits::Table(parts), Written::Table(table)) => {
                self.parts(key, at, parts, table);
                true
            }
            (Admits::OneOf(parts), Written::Table(table)) => {
                self.parts(key, at, parts, table);
                let written = parts.iter().filter(|part| table.contains_key(part.name));
                written.count() == 1
            }
            (Admits::Tables(parts), Written::Array(tables)) => {
                for (number, one) in (1_usize..).zip(tables) {
                    let at = format!("{at}[{number}]");
                    self.value(key, &at, Admits::Table(parts), one);
                }
                !tables.is_empty()
            }
            _ => false,
        };
        if !is_right {
            self.faults.push(faults::value(at, key));
        }
    }

    /// What goes inside a table.
    fn parts(&mut self, key: &Key, at: &str, parts: &'static [Part], table: &Table) {
        for part in parts {
            let at = inside(at, part.name);
            match (table.get(part.name), part.need) {
                (Some(value), _) => self.value(key, &at, part.admits, value),
                (None, Need::Always) => self.faults.push(faults::missing(&at, key)),
                (None, Need::With(other)) if table.contains_key(other) => {
                    self.faults.push(faults::missing(&at, key));
                }
                (None, _) => {}
            }
        }
        for (name, value) in table {
            if parts.iter().any(|part| part.name == name) {
                continue;
            }
            for name in ends(&as_written(name), value) {
                let near = nearest(&name, parts.iter().map(|part| part.name));
                let near = near.map(|near| inside(at, near));
                let at = format!("{at}.{name}");
                self.faults.push(faults::unknown(&at, near));
            }
        }
    }

    /// What is not in the table of keys.
    fn unknown_keys(&mut self, table: &Table) {
        let mut left: Vec<(String, &Written)> = named(table);
        left.reverse();
        while let Some((name, value)) = left.pop() {
            let group = format!("{name}.");
            if KEYS.iter().any(|key| key.name == name) {
                continue;
            }
            match value {
                Written::Table(table) if KEYS.iter().any(|key| key.name.starts_with(&group)) => {
                    let inner = named(table).into_iter().rev();
                    left.extend(inner.map(|(name, value)| (format!("{group}{name}"), value)));
                }
                value => {
                    for name in ends(&name, value) {
                        let near = nearest(&name, KEYS.iter().map(|key| key.name));
                        let near = near.map(str::to_owned);
                        self.faults.push(faults::unknown(&name, near));
                    }
                }
            }
        }
    }

    fn file(&mut self, at: &str, content: Content, path: &str) {
        let path = Path::new(path);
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
        Need::InProvider => find(table, "identity.mode").and_then(Written::as_str) != Some("local"),
        Need::WithModels => {
            let models = find(table, "models").and_then(Written::as_array);
            models.is_some_and(|models| !models.is_empty())
        }
        Need::With(_) | Need::Default(_) | Need::Never => false,
    }
}

fn named(table: &Table) -> Vec<(String, &Written)> {
    let members = table.iter();
    members
        .map(|(name, value)| (as_written(name), value))
        .collect()
}

/// The whole name of what is inside something.
fn inside(at: &str, name: &str) -> String {
    format!("{at}.{}", as_written(name))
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

/// The names of what is written in a table that does not exist, or the only one of a value.
fn ends(name: &str, value: &Written) -> Vec<String> {
    match value {
        Written::Table(table) if !table.is_empty() => {
            let inner = named(table).into_iter();
            inner
                .flat_map(|(inner, value)| ends(&format!("{name}.{inner}"), value))
                .collect()
        }
        _ => vec![name.to_owned()],
    }
}
