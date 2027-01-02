//! What was written after the name of the program (AUD-2.5).

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use crate::base64url;
use crate::words::{Language, given};

pub(crate) const PROGRAM: &str = "nucifraga-verify";
/// Its only form, which is not a text: nothing of it is translated.
pub(crate) const FORM: &str = "nucifraga-verify --key <kid> [--storage <folder>] [--outside <folder>] [--language <es|en>] [--json]";

/// What has to be verified. At least one of the two folders is there, and one key.
pub(crate) struct Order {
    pub(crate) keys: Vec<String>,
    pub(crate) storage: Option<PathBuf>,
    pub(crate) outside: Option<PathBuf>,
}

/// Why nothing is verified: `NUC_DEL_COMMAND`, by its case.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Misuse {
    Form,
    /// No folder was given.
    Folders,
    /// What was given for an argument is not what it is. Of which one, and what was given, as it is shown.
    Value(&'static str, String),
}

/// How it has to be answered, also when the rest is written wrongly.
pub(crate) struct Manner {
    pub(crate) language: Option<Language>,
    pub(crate) json: bool,
}

impl Manner {
    pub(crate) fn read(arguments: &[OsString]) -> Self {
        let pairs = arguments.windows(2);
        let mut languages = pairs.filter_map(|pair| match pair {
            [option, code] if option == "--language" => Language::of_code(code.to_str()?),
            _ => None,
        });
        Self {
            language: languages.next(),
            json: arguments.iter().any(|one| one == "--json"),
        }
    }
}

impl Order {
    pub(crate) fn read(arguments: &[OsString]) -> Result<Self, Misuse> {
        let mut keys = Vec::new();
        let (mut storage, mut outside, mut language) = (None, None, None);
        let mut json = None;
        let mut arguments = arguments.iter();
        while let Some(option) = arguments.next() {
            if option == "--json" {
                once(&mut json, ())?;
                continue;
            }
            let value = arguments.next().ok_or(Misuse::Form)?;
            match option.to_str() {
                Some("--key") => keys.push(key(value)?),
                Some("--storage") => once(&mut storage, folder("storage-folder", value)?)?,
                Some("--outside") => once(&mut outside, folder("outside-folder", value)?)?,
                Some("--language") => {
                    let code = value.to_str().and_then(Language::of_code);
                    once(&mut language, code.ok_or(Misuse::Form)?)?;
                }
                _ => return Err(Misuse::Form),
            }
        }
        if storage.is_none() && outside.is_none() {
            return Err(Misuse::Folders);
        }
        if keys.is_empty() {
            return Err(Misuse::Form);
        }
        Ok(Self {
            keys,
            storage,
            outside,
        })
    }
}

/// An option that is there twice would leave one of its values unread.
fn once<T>(place: &mut Option<T>, value: T) -> Result<(), Misuse> {
    match place.replace(value) {
        Some(_) => Err(Misuse::Form),
        None => Ok(()),
    }
}

/// A `kid`, which may begin with `--`.
fn key(value: &OsStr) -> Result<String, Misuse> {
    let kid = value.to_str().filter(|text| {
        let bytes = base64url::read(text);
        bytes.is_some_and(|bytes| bytes.len() == 32)
    });
    match kid {
        Some(kid) => Ok(kid.to_owned()),
        None if is_option(value) => Err(Misuse::Form),
        None => Err(Misuse::Value("kid", given(value))),
    }
}

fn folder(argument: &'static str, value: &OsStr) -> Result<PathBuf, Misuse> {
    if is_option(value) {
        return Err(Misuse::Form);
    }
    let path = Path::new(value);
    match std::fs::read_dir(path) {
        Ok(_) => Ok(path.to_owned()),
        Err(_) => Err(Misuse::Value(argument, given(value))),
    }
}

/// What begins with `--` is never taken as a folder (DEL-2.3).
fn is_option(value: &OsStr) -> bool {
    value.as_encoded_bytes().starts_with(b"--")
}
