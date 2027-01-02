//! What a person reads: the texts in both languages (TXT-1.4) and what fills their braces (TXT-1.5).

use std::collections::BTreeMap;
use std::ffi::OsStr;

/// The longest value that is not cut, and what is left of a longer one at each end.
const LONGEST: usize = 100;
const KEPT: (usize, usize) = (60, 39);
/// What is left of a path inside a folder that the program did not write.
const LONGEST_PATH: usize = 300;

/// Characters that are not seen, or not well, besides those of control and the spaces.
const UNSEEN: [(u32, u32); 19] = [
    (0xAD, 0xAD),
    (0x34F, 0x34F),
    (0x61C, 0x61C),
    (0x115F, 0x1160),
    (0x17B4, 0x17B5),
    (0x180B, 0x180F),
    (0x200B, 0x200F),
    (0x2028, 0x202E),
    (0x2060, 0x206F),
    (0x2800, 0x2800),
    (0x3164, 0x3164),
    (0xFE00, 0xFE0F),
    (0xFEFF, 0xFEFF),
    (0xFFA0, 0xFFA0),
    (0xFFF0, 0xFFFB),
    (0x1_3430, 0x1_343F),
    (0x1_BCA0, 0x1_BCA3),
    (0x1_D173, 0x1_D17A),
    (0xE_0000, 0xE_0FFF),
];

/// The texts of one language, by their key.
pub(crate) struct Words(BTreeMap<String, String>);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Language {
    English,
    Spanish,
}

impl Language {
    /// By its code, as `--language` is written.
    pub(crate) fn of_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::English),
            "es" => Some(Self::Spanish),
            _ => None,
        }
    }

    /// That of the operating system if it is Spanish, and otherwise English (DEL-2.3): `es`, `es_VE.UTF-8`.
    pub(crate) fn of_system(says: Option<&str>) -> Self {
        let code = says.and_then(|says| says.split(['_', '.', '@', '-']).next());
        if code.is_some_and(|code| code.eq_ignore_ascii_case("es")) {
            Self::Spanish
        } else {
            Self::English
        }
    }
}

impl Words {
    /// It fails only if the program was built with a catalog that is not one.
    pub(crate) fn read(language: Language) -> Result<Self, serde_json::Error> {
        let catalog = match language {
            Language::English => include_str!("texts/en.json"),
            Language::Spanish => include_str!("texts/es.json"),
        };
        let texts: BTreeMap<String, serde_json::Value> = serde_json::from_str(catalog)?;
        let texts = texts.into_iter();
        let texts = texts.filter_map(|(key, text)| Some((key, text.as_str()?.to_owned())));
        Ok(Self(texts.collect()))
    }

    /// How many there are.
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.0.len()
    }

    /// The text with its braces filled. One without its text is said by its key, and a test finds it.
    pub(crate) fn say(&self, key: &str, values: &[(&str, String)]) -> String {
        let text = self.0.get(key).map_or(key, String::as_str);
        let mut said = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            said.push_str(before);
            let (name, after) = after.split_once('}').unwrap_or((after, ""));
            let value = values.iter().find(|(one, _)| *one == name);
            said.push_str(value.map_or(name, |(_, value)| value));
            rest = after;
        }
        said.push_str(rest);
        said
    }
}

/// A value that the person wrote, short and with everything seen.
pub(crate) fn given(value: &OsStr) -> String {
    let seen = seen(value);
    if seen.chars().count() <= LONGEST {
        return seen;
    }
    let length = seen.chars().count();
    let begins = seen.chars().take(KEPT.0);
    let ends = seen.chars().skip(length.saturating_sub(KEPT.1));
    begins.chain(['…']).chain(ends).collect()
}

/// The name of a file or of a folder that is inside one of those that are looked at.
pub(crate) fn file_name(name: &OsStr) -> String {
    seen(name)
}

/// A path inside a folder, as a report admits it: one of ours is never so long.
pub(crate) fn inside(path: &str) -> String {
    path.chars().take(LONGEST_PATH).collect()
}

/// As a path: each byte that is not text as `%FF`, and each character that is not seen as its number.
fn seen(path: &OsStr) -> String {
    let mut text = String::new();
    for chunk in path.as_encoded_bytes().utf8_chunks() {
        text.push_str(chunk.valid());
        for byte in chunk.invalid() {
            text.push_str(&format!("%{byte:02X}"));
        }
    }
    let parts = text.split('/').map(part);
    parts.collect::<Vec<_>>().join("/")
}

/// A part of a path: a space at its beginning or at its end is not seen either.
fn part(part: &str) -> String {
    let last = part.chars().count().saturating_sub(1);
    let characters = part.chars().enumerate();
    characters
        .map(|(at, one)| {
            if is_unseen(one) || one == ' ' && (at == 0 || at == last) {
                format!("U+{:04X}", u32::from(one))
            } else {
                one.to_string()
            }
        })
        .collect()
}

fn is_unseen(character: char) -> bool {
    let number = u32::from(character);
    character.is_control()
        || character.is_whitespace() && character != ' '
        || UNSEEN
            .iter()
            .any(|(first, last)| (*first..=*last).contains(&number))
}
