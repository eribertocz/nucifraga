//! Texts, which always have a form and a maximum (CON-1.5).

use std::fmt;
use std::marker::PhantomData;

use icu_normalizer::ComposingNormalizerBorrowed;

use crate::form::{Digest, Form, Moment, Release};
use crate::{Json, Refusal, Shape, form};

/// A text of a form, with as many characters as its limits say, both included.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Text<F, const LEAST: usize, const MOST: usize> {
    content: String,
    form: PhantomData<F>,
}

/// The hash of a document or of a file: 64 lower case hexadecimal digits.
pub type Hash = Text<Digest, 0, 200>;

/// An instant, in UTC and with its milliseconds.
pub type UtcInstant = Text<Moment, 0, 200>;

/// The name of a thing inside the storage.
pub type Identifier = Text<form::Identifier, 0, 200>;

/// The version of a contract with this major number.
pub type ContractVersion<const MAJOR: u64> = Text<Release<MAJOR>, 0, 40>;

impl<F: Form, const LEAST: usize, const MOST: usize> Text<F, LEAST, MOST> {
    /// A text of ours, in Unicode NFC (FMT-1.3).
    ///
    /// # Errors
    ///
    /// It does not have the form, or it is shorter or longer than its limits.
    pub fn ours(text: &str) -> Result<Self, Refusal> {
        let normalizer = ComposingNormalizerBorrowed::new_nfc();
        Self::as_it_came(normalizer.normalize(text).into_owned())
    }

    /// A text of a module, or one that was already written: it identifies something there, so nothing in it changes
    /// (FMT-1.3).
    ///
    /// # Errors
    ///
    /// It does not have the form, or it is shorter or longer than its limits.
    pub fn as_it_came(text: String) -> Result<Self, Refusal> {
        let length = text.chars().count();
        if length < LEAST {
            Err(Refusal::here("minLength"))
        } else if length > MOST {
            Err(Refusal::here("maxLength"))
        } else if !F::admits(&text) {
            Err(Refusal::here("pattern"))
        } else {
            Ok(Self::known(text))
        }
    }

    /// The text itself.
    pub fn as_str(&self) -> &str {
        &self.content
    }
}

impl<F, const LEAST: usize, const MOST: usize> Text<F, LEAST, MOST> {
    /// A text that this crate made, and that has its form by how it was made.
    pub(crate) fn known(content: String) -> Self {
        Self {
            content,
            form: PhantomData,
        }
    }
}

impl<const MAJOR: u64> ContractVersion<MAJOR> {
    /// The first version with this major number, as `1.0.0`.
    pub fn first() -> Self {
        Self::known(format!("{MAJOR}.0.0"))
    }
}

/// It may hold a text of a person or a figure, so it is not printed (ENG-1.13).
impl<F, const LEAST: usize, const MOST: usize> fmt::Debug for Text<F, LEAST, MOST> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a text")
    }
}

impl<F: Form, const LEAST: usize, const MOST: usize> Shape for Text<F, LEAST, MOST> {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        match json {
            Json::Text(text) => Self::as_it_came(text),
            _ => Err(Refusal::here("type")),
        }
    }

    fn to_json(&self) -> Json {
        Json::Text(self.content.clone())
    }
}
