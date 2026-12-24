//! Why a document is not accepted.

/// It names the place and the reason, and never what the document held there (ENG-1.13).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Refusal {
    /// The bytes are not a JSON that FMT-1 admits.
    NotJson,
    /// The schema of the document refuses it.
    OutOfSchema {
        /// The place, as a JSON Pointer.
        at: String,
        /// The word of the schema that refuses it.
        keyword: &'static str,
    },
}

impl Refusal {
    /// What a word of the schema refuses in the value itself.
    pub(crate) fn here(keyword: &'static str) -> Self {
        Self::OutOfSchema {
            at: String::new(),
            keyword,
        }
    }

    /// The same, seen from the object or the list that holds the value. No name of a schema has `/` or `~`, which a
    /// JSON Pointer would write in another way.
    pub(crate) fn inside(self, place: &str) -> Self {
        match self {
            Self::NotJson => Self::NotJson,
            Self::OutOfSchema { at, keyword } => Self::OutOfSchema {
                at: format!("/{place}{at}"),
                keyword,
            },
        }
    }
}
