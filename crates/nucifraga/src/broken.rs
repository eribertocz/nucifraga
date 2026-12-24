//! What only a mistake of the program can cause while it answers.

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
