//! The texts that a person reads, in both languages (TXT-1). They are in the catalogs, never in the code (ENG-1.10).

mod values;

use nucifraga_contracts::Word;
use toml::Table;

use crate::broken::Broken;
use crate::named::find;

pub use values::{Value, shortened};

/// A language of the texts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Language {
    /// `en`.
    English,
    /// `es`.
    Spanish,
}

impl Word for Language {
    const ALL: &'static [Self] = &[Self::English, Self::Spanish];

    fn word(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
        }
    }
}

impl Language {
    /// That of the operating system if it is Spanish, and otherwise English (DEL-2.3). It receives how a variable of
    /// the environment is read; the first one that says something decides, as POSIX orders them.
    pub fn of_system(variable: impl Fn(&str) -> Option<String>) -> Self {
        let mut said = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(variable);
        let locale = said.find(|locale| !locale.is_empty()).unwrap_or_default();
        let language = locale
            .split(['_', '-', '.', '@'])
            .next()
            .unwrap_or_default();
        if language.eq_ignore_ascii_case(Self::Spanish.word()) {
            Self::Spanish
        } else {
            Self::English
        }
    }
}

/// The texts of one language.
pub struct Catalog {
    language: Language,
    texts: Table,
}

impl Catalog {
    /// # Errors
    ///
    /// The catalog that the program carries is broken.
    pub fn of(language: Language) -> Result<Self, Broken> {
        let written = match language {
            Language::English => include_str!("texts/en.toml"),
            Language::Spanish => include_str!("texts/es.toml"),
        };
        let texts = written.parse().map_err(|_| Broken::Catalog)?;
        Ok(Self { language, texts })
    }

    /// The text of a key, with its braces.
    ///
    /// # Errors
    ///
    /// There is none.
    pub fn text(&self, key: &str) -> Result<&str, Broken> {
        // The key of a text may begin with that of another one, which holds no more keys: there it is written between quotes.
        let under_another = || {
            let (above, last) = key.rsplit_once('.')?;
            let (group, other) = above.rsplit_once('.')?;
            find(&self.texts, group)?.get(format!("{other}.{last}"))
        };
        let text = find(&self.texts, key).or_else(under_another);
        let text = text.and_then(toml::Value::as_str);
        text.ok_or_else(|| Broken::NoText(key.to_owned()))
    }

    /// The text of a key with its braces filled. A sentence of which nothing fills the braces is left out (TXT-1.5).
    ///
    /// # Errors
    ///
    /// There is no such text, or a word between braces is not among the values.
    pub fn fill(&self, key: &str, values: &[(&'static str, Value)]) -> Result<String, Broken> {
        let is_empty = |sentence: &&str| {
            let nothing = values.iter().filter(|(_, value)| *value == Value::Nothing);
            nothing
                .into_iter()
                .any(|(name, _)| sentence.contains(&format!("{{{name}}}")))
        };
        let sentences = self.text(key)?.split_inclusive(['.', '?']);
        let text: String = sentences.filter(|sentence| !is_empty(sentence)).collect();
        let mut filled = String::new();
        let mut rest = text.trim_start();
        while let Some((before, after)) = rest.split_once('{') {
            filled.push_str(before);
            rest = match after.split_once('}') {
                Some((name, after)) if is_name(name) => {
                    let value = values.iter().find(|(one, _)| *one == name);
                    let (_, value) = value.ok_or_else(|| Broken::NoValue {
                        key: key.to_owned(),
                        name: name.to_owned(),
                    })?;
                    filled.push_str(&value.written(self)?);
                    after
                }
                _ => {
                    filled.push('{');
                    after
                }
            };
        }
        filled.push_str(rest);
        Ok(filled)
    }
}

/// `{ file = "path" }` is part of a text, and not a place to fill.
fn is_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|one| one.is_ascii_lowercase())
}
