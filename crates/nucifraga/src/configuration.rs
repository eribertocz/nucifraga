//! The file of configuration (CFG-1): what it may say, and what is wrong in one. Nothing here repeats a value that was
//! written in it (TXT-1.2).

mod address;
mod agreement;
mod examination;
mod faults;
mod files;
mod forms;
mod keys;
mod kinds;
mod listening;
mod names;
mod parts;
mod places;

use std::path::{Path, PathBuf};

use nucifraga_contracts::Word;
use nucifraga_store::{InstallationKey, is_of_the_network};
use toml::Table;

use crate::answer::{Fault, Faults, Note};
use crate::named::find;
use crate::texts::{Language, Value};
use crate::version::THIS;
use examination::Examination;

pub(crate) use faults::{secret_file, unreadable};
pub use files::{Content, installation_key};
pub use forms::{Address, Form};
pub use keys::{Admits, KEYS, Key, Need};
pub(crate) use listening::{CertificateContent, CertificateFiles, Listening};
pub(crate) use names::{ADDRESS, LISTEN_PORT, STORAGE_KEY, STORAGE_PATH};
pub use parts::{Admitted, Part, SECRET_FILE};

/// What was found in a file of configuration.
pub struct Examined {
    /// The language that it asks for.
    pub language: Option<Language>,
    /// What has to be corrected.
    pub faults: Faults,
    /// What is no fault.
    pub notes: Vec<Note>,
    table: Table,
}

/// Where the service listens, or what has to be corrected, and the language that the file asks for.
pub(crate) type Found = (Result<Listening, Faults>, Option<Language>);

/// Where a configuration says that things are kept: none of these is inside another (STO-4.14).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Places {
    /// The storage, and the copy outside if it is in a folder.
    pub(crate) folders: Vec<PathBuf>,
    /// The files of the keys that an administrator keeps (FMT-5.7).
    pub(crate) keys: Vec<PathBuf>,
}

impl Places {
    pub(crate) fn all(&self) -> impl Iterator<Item = &PathBuf> {
        self.folders.iter().chain(&self.keys)
    }
}

/// The storage of a configuration, for whoever has to write in it.
pub struct Storage {
    /// Where it is.
    pub path: PathBuf,
    /// What opens it.
    pub key: InstallationKey,
}

impl Examined {
    /// Where it listens, if the whole configuration is right.
    ///
    /// # Errors
    ///
    /// What has to be corrected.
    pub(crate) fn listening(self) -> Result<Listening, Faults> {
        match Listening::of(&self.table) {
            Some(listening) if self.faults.count() == 0 => Ok(listening),
            _ => Err(self.faults),
        }
    }

    /// The storage, if the whole configuration is right.
    ///
    /// # Errors
    ///
    /// What has to be corrected.
    pub fn storage(&self) -> Result<Storage, Faults> {
        self.storage_unless(&self.faults)
    }

    /// The storage to restore, which does not ask for the key that signs the record (FMT-5.7).
    ///
    /// # Errors
    ///
    /// What has to be corrected of the rest.
    pub(crate) fn storage_to_restore(&self) -> Result<Storage, Faults> {
        self.storage_unless(&faults::without_file_of(&self.faults, names::SIGNING_KEY))
    }

    /// Where the configuration says that things are kept.
    pub(crate) fn places(&self) -> Places {
        let named = places::named(&self.table);
        let of = |is_key: bool| {
            let some = named.iter().filter(move |place| place.is_key() == is_key);
            some.map(|place| place.path.clone()).collect()
        };
        Places {
            folders: of(false),
            keys: of(true),
        }
    }

    fn storage_unless(&self, faults: &Faults) -> Result<Storage, Faults> {
        if faults.count() > 0 {
            return Err(faults.clone());
        }
        let file = find(&self.table, &format!("{STORAGE_KEY}.file")).and_then(toml::Value::as_str);
        let key = file.and_then(|file| installation_key(Path::new(file)));
        match (storage_path(&self.table), key) {
            (Some(path), Some(key)) => Ok(Storage { path, key }),
            // It was there a moment ago.
            _ => Err(secret_file(STORAGE_KEY).into()),
        }
    }
}

/// Reads only where the service of a configuration listens, and its language. It looks at no other file, so a storage that
/// does not answer is not waited for; nor at the other keys, so a service that runs is found although somebody has just
/// written badly one.
///
/// # Errors
///
/// What has to be corrected of those keys.
pub(crate) fn find_service(file: &Path) -> Found {
    let table = match read(file) {
        Ok(table) => table,
        Err(fault) => return (Err(fault.into()), None),
    };
    let listening = Listening::of(&table).ok_or_else(|| {
        let mut examination = Examination::default();
        for key in KEYS
            .iter()
            .filter(|key| Listening::KEYS.contains(&key.name))
        {
            examination.key(key, &table);
        }
        examination.faults
    });
    (listening, language(&table))
}

/// Reads a file of configuration and the secrets that it names. It changes nothing.
pub fn examine(file: &Path) -> Examined {
    examine_on(file, is_of_the_network)
}

/// The same, where this says which folders are on a disk of the network.
pub(crate) fn examine_on(file: &Path, is_of_the_network: impl Fn(&Path) -> bool) -> Examined {
    let table = match read(file) {
        Ok(table) => table,
        Err(fault) => {
            return Examined {
                language: None,
                faults: fault.into(),
                notes: Vec::new(),
                table: Table::new(),
            };
        }
    };
    let mut examination = Examination::default();
    examination.whole(&table);
    let mut faults = examination.faults;
    agreement::check(&table, &mut faults);
    if storage_path(&table).is_some_and(|path| is_of_the_network(&path)) {
        faults.push(faults::network_disk(STORAGE_PATH));
    }
    places::check(&table, &mut faults);
    if faults.count() == 0 {
        let read = CertificateFiles::of(&table).map(|files| files.read()?.certificate());
        if let Some(Err(name)) = read {
            faults.push(secret_file(name));
        }
    }
    let mut notes = notes(&table);
    notes.extend(examination.notes);
    Examined {
        language: language(&table),
        faults,
        notes,
        table,
    }
}

/// The folder of the storage, if it is a complete path.
fn storage_path(table: &Table) -> Option<PathBuf> {
    let path = Path::new(find(table, STORAGE_PATH)?.as_str()?);
    path.is_absolute().then(|| path.to_owned())
}

fn read(file: &Path) -> Result<Table, Fault> {
    let bytes = files::read(file).map_err(|_| faults::unreadable(file))?;
    let line = |before: usize| {
        let ends = bytes.iter().take(before).filter(|byte| **byte == b'\n');
        faults::form(ends.count().saturating_add(1))
    };
    let text = std::str::from_utf8(&bytes).map_err(|error| line(error.valid_up_to()))?;
    text.parse().map_err(|error: toml::de::Error| {
        // The error itself is not said: it repeats the line.
        line(error.span().map_or(0, |place| place.start))
    })
}

fn language(table: &Table) -> Option<Language> {
    let word = find(table, names::LANGUAGE)?.as_str()?;
    let known = Language::ALL.iter().find(|one| one.word() == word);
    known.copied()
}

fn notes(table: &Table) -> Vec<Note> {
    let is_written = |key: &&Key| find(table, key.name).is_some();
    let without_effect = KEYS
        .iter()
        .filter(|key| key.since > THIS)
        .filter(is_written);
    let mut notes: Vec<Note> = without_effect
        .map(|key| {
            let later = Value::Whole(key.since.to_string());
            let key = Value::Whole(key.name.to_owned());
            Note::new("check.note.no-effect", vec![("key", key), ("later", later)])
        })
        .collect();
    for (group, note) in [
        (names::TIME_ZONE, "check.note.time-zone"),
        ("modules.", "check.note.no-modules"),
        (names::OUTSIDE_COPY, "check.note.no-outside-copy"),
    ] {
        let mut keys = KEYS.iter().filter(|key| key.name.starts_with(group));
        if !keys.any(|key| is_written(&key)) {
            notes.push(Note::new(note, Vec::new()));
        }
    }
    notes
}
