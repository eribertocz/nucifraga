//! Closed lists of words.

use crate::{Json, Refusal, Shape};

/// One of a closed list of words, which a schema writes as `enum`.
pub trait Word: Copy + 'static {
    /// All of them.
    const ALL: &'static [Self];

    /// The word, as the documents say it.
    fn word(self) -> &'static str;
}

impl<W: Word> Shape for W {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let known = match &json {
            Json::Text(text) => W::ALL.iter().find(|one| one.word() == text),
            _ => None,
        };
        known.copied().ok_or_else(|| Refusal::here("enum"))
    }

    fn to_json(&self) -> Json {
        Json::Text(self.word().to_owned())
    }
}
