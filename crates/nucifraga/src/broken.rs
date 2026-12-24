//! What only a mistake of the program can cause while it answers.

use std::fmt;

use nucifraga_contracts::Refusal;

/// Why there is no answer. It names keys of the catalogs, and never what fills them (ENG-1.13).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Broken {
    /// A catalog is not valid TOML.
    Catalog,
    /// The catalog does not have this text.
    NoText(String),
    /// Nobody said what fills these braces of this text.
    NoValue {
        /// The key of the text.
        key: String,
        /// The word between the braces.
        name: String,
    },
    /// The contract of the report does not admit it.
    Report(Refusal),
}

impl From<Refusal> for Broken {
    fn from(refusal: Refusal) -> Self {
        Self::Report(refusal)
    }
}

/// For whoever helps: the part of the program that is broken, and the place in it.
impl fmt::Display for Broken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Catalog => formatter.write_str("texts"),
            Self::NoText(key) => write!(formatter, "texts: {key}"),
            Self::NoValue { key, name } => write!(formatter, "texts: {key} {{{name}}}"),
            Self::Report(Refusal::NotJson) => formatter.write_str("report"),
            Self::Report(Refusal::OutOfSchema { at, keyword }) => {
                write!(formatter, "report: {at} {keyword}")
            }
        }
    }
}
