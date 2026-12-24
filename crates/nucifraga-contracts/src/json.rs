//! What any document holds.

use std::fmt;

use crate::{Integer, Object};

/// A value of JSON, as FMT-1 admits it: numbers are whole and exact, and no name is repeated.
#[derive(Clone, Eq, PartialEq)]
pub enum Json {
    /// `null`.
    Null,
    /// `true` or `false`.
    Truth(bool),
    /// A number.
    Number(Integer),
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Json>),
    /// An object.
    Object(Object),
}

impl Json {
    /// How many lists and objects are one inside another, with itself (FMT-1.5).
    pub(crate) fn levels(&self) -> usize {
        match self {
            Self::List(items) => above(items.iter()),
            Self::Object(object) => object.levels(),
            Self::Null | Self::Truth(_) | Self::Number(_) | Self::Text(_) => 0,
        }
    }
}

impl Object {
    pub(crate) fn levels(&self) -> usize {
        above(self.members().map(|(_, value)| value))
    }
}

fn above<'a>(inner: impl Iterator<Item = &'a Json>) -> usize {
    inner.map(Json::levels).max().unwrap_or(0).saturating_add(1)
}

/// Only its kind: it may hold a text of a person or a figure (ENG-1.13).
impl fmt::Debug for Json {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Null => "null",
            Self::Truth(_) => "a truth",
            Self::Number(_) => "a number",
            Self::Text(_) => "a text",
            Self::List(_) => "a list",
            Self::Object(_) => "an object",
        })
    }
}

impl fmt::Debug for Object {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an object")
    }
}
