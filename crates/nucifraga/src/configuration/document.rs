//! A file of configuration that was read: what it says, and where.

use std::path::Path;

use toml::Table;

use super::faults;
use super::files;
use super::lines::{Lines, line_of};
use crate::answer::Fault;
use crate::storage::shown;

/// Where an error is (CFG-1.5).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Position {
    /// The file, as it is told.
    pub(super) file: String,
    pub(super) line: usize,
}

/// What a file of configuration holds.
pub(super) struct Document {
    file: String,
    pub(super) table: Table,
    pub(super) lines: Lines,
}

impl Document {
    /// Reads a file.
    ///
    /// # Errors
    ///
    /// It cannot be read, or it is not valid.
    pub(super) fn read(path: &Path) -> Result<Self, Fault> {
        let bytes = files::read(path).map_err(|_| faults::unreadable(path))?;
        let file = shown(path);
        let wrong = |place: usize| {
            faults::form(Position {
                file: file.clone(),
                line: line_of(&bytes, place),
            })
        };
        let text = std::str::from_utf8(&bytes).map_err(|error| wrong(error.valid_up_to()))?;
        let table = text.parse().map_err(|error: toml::de::Error| {
            // The error itself is not said: it repeats the line.
            wrong(error.span().map_or(0, |place| place.start))
        })?;
        let lines = Lines::of(text).ok_or_else(|| wrong(0))?;
        Ok(Self { file, table, lines })
    }

    pub(super) fn at(&self, line: usize) -> Position {
        Position {
            file: self.file.clone(),
            line,
        }
    }

    /// Where a key is written.
    pub(super) fn position(&self, name: &str) -> Position {
        self.at(self.lines.named(name).line)
    }

    /// Where a secret says its file.
    pub(super) fn position_of_file(&self, name: &str) -> Position {
        self.at(self.lines.named(name).part("file").line)
    }

    /// Where a key that is missing should be.
    pub(super) fn header(&self, name: &str) -> Position {
        self.at(self.lines.header(name))
    }
}
