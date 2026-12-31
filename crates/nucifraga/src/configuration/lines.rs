//! In which line of the file each thing is written (CFG-1.5).

use std::collections::BTreeMap;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

/// Something of the file with what it has inside.
pub(super) struct Lines {
    /// Of a key, that in which it is written; of a table, that of its header; of a thing of a list, that in which it begins.
    pub(super) line: usize,
    inside: Inside,
}

enum Inside {
    Nothing,
    Table(BTreeMap<String, Lines>),
    List(Vec<Lines>),
}

/// The places of a text in which a line ends.
struct Ends(Vec<usize>);

impl Ends {
    fn of(text: &[u8]) -> Self {
        let places = text.iter().enumerate().filter(|(_, byte)| **byte == b'\n');
        Self(places.map(|(place, _)| place).collect())
    }

    fn line(&self, place: usize) -> usize {
        self.0.partition_point(|end| *end < place).saturating_add(1)
    }
}

/// The line of a place of a text, counting from 1.
pub(super) fn line_of(text: &[u8], place: usize) -> usize {
    Ends::of(text).line(place)
}

impl Lines {
    /// Those of a text. Nothing, if it is not valid.
    pub(super) fn of(text: &str) -> Option<Self> {
        let table = DeTable::parse(text).ok()?;
        Some(Self::of_table(
            1,
            table.get_ref(),
            &Ends::of(text.as_bytes()),
        ))
    }

    fn of_table(line: usize, table: &DeTable<'_>, ends: &Ends) -> Self {
        let inside = table.iter().map(|(name, value)| {
            let line = ends.line(name.span().start);
            (
                name.get_ref().to_string(),
                Self::of_value(line, value, ends),
            )
        });
        Self {
            line,
            inside: Inside::Table(inside.collect()),
        }
    }

    fn of_value(line: usize, value: &Spanned<DeValue<'_>>, ends: &Ends) -> Self {
        match value.get_ref() {
            DeValue::Table(table) => Self::of_table(line, table, ends),
            DeValue::Array(items) => {
                let items = items.iter();
                let items =
                    items.map(|item| Self::of_value(ends.line(item.span().start), item, ends));
                Self {
                    line,
                    inside: Inside::List(items.collect()),
                }
            }
            _ => Self {
                line,
                inside: Inside::Nothing,
            },
        }
    }

    /// What has a name inside this. What is not written is where this is.
    pub(super) fn part(&self, name: &str) -> &Self {
        match &self.inside {
            Inside::Table(table) => table.get(name).unwrap_or(self),
            _ => self,
        }
    }

    /// A thing of a list, counting from 1.
    pub(super) fn item(&self, number: usize) -> &Self {
        let item = match &self.inside {
            Inside::List(items) => number.checked_sub(1).and_then(|before| items.get(before)),
            _ => None,
        };
        item.unwrap_or(self)
    }

    /// What has a whole name, such as `identity.issuers[2].id`, in which no part goes between quotes.
    pub(super) fn named(&self, name: &str) -> &Self {
        name.split('.').fold(self, |above, part| {
            let (list, number) = part.split_once('[').unwrap_or((part, ""));
            let number = number.trim_end_matches(']').parse();
            let named = above.part(list);
            number.map_or(named, |number| named.item(number))
        })
    }

    /// The line of the table in which a key should be, or the first one if there is no table there.
    pub(super) fn header(&self, name: &str) -> usize {
        let above = name.rsplit_once('.').map_or("", |(above, _)| above);
        let table = above.split('.').filter(|part| !part.is_empty());
        let table = table.into_iter().try_fold(self, |above, part| {
            let Inside::Table(table) = &above.inside else {
                return None;
            };
            table.get(part)
        });
        match table {
            Some(table) if matches!(table.inside, Inside::Table(_)) => table.line,
            _ => 1,
        }
    }
}
