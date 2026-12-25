//! `nucifraga keys`: makes the keys that an administrator keeps (FMT-5.5), and changes that of the storage (FMT-5.4).

use std::io::ErrorKind;
use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_store::{
    ChangeFailure, Damage, KeyChange, SystemDisk, SystemRandomness, change_key, new_key_files,
    shown_name,
};

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::{KEYS_CHANGE, KEYS_NEW};
use crate::configuration::{Places, Storage, examine, installation_key};
use crate::inside::apart;
use crate::storage::{damaged, not_expected, not_open, of_key, unavailable};
use crate::texts::{Language, Value};

/// Makes both files in a folder.
pub fn new(folder: &Path) -> Answer {
    let written = shown_name(folder.as_os_str());
    let path = || vec![("path", Value::Written(written.clone()))];
    let fault = |code, case| Fault::new(code, case, &written, path()).into();
    let (faults, notes) = match new_key_files(folder, &SystemDisk, &SystemRandomness) {
        Ok(()) => (Faults::default(), sentences_of_new(path())),
        Err(refused) => {
            let fault = match refused.kind() {
                ErrorKind::AlreadyExists => fault(Code::StoNotEmpty, "keys"),
                ErrorKind::StorageFull => fault(Code::StoUnavailable, "full"),
                _ => fault(Code::StoUnavailable, "access"),
            };
            (fault, Vec::new())
        }
    };
    Answer::new(KEYS_NEW, faults, notes)
}

fn sentences_of_new(path: Vec<(&'static str, Value)>) -> Vec<Note> {
    let mut sentences = vec![
        Note::new("keys.new.done", path),
        Note::new("keys.new.keep", Vec::new()),
    ];
    if cfg!(windows) {
        sentences.push(Note::new("keys.new.windows", Vec::new()));
    }
    sentences
}

/// Changes the key of the storage of a configuration for that of a file, and gives the language of the configuration.
pub fn change(configuration: &Path, file: &Path, damage: Damage) -> (Answer, Option<Language>) {
    let examined = examine(configuration);
    let language = examined.language;
    let changed = examined.storage();
    let changed =
        changed.and_then(|storage| change_storage(&storage, &examined.places(), file, damage));
    let (faults, notes) = match changed {
        Ok(()) => {
            let sentences = ["keys.change.done", "keys.change.keep"];
            let sentences = sentences.map(|key| Note::new(key, Vec::new()));
            (Faults::default(), sentences.into())
        }
        Err(faults) => (faults, Vec::new()),
    };
    (Answer::new(KEYS_CHANGE, faults, notes), language)
}

fn change_storage(
    storage: &Storage,
    places: &Places,
    file: &Path,
    damage: Damage,
) -> Result<(), Faults> {
    // Two keys may be the same file: then there is nothing to change.
    apart(&[file], &places.folders)?;
    let not_a_key = || Faults::from(not_expected(file, "new-key-file"));
    let new = installation_key(file).ok_or_else(not_a_key)?;
    let change = KeyChange {
        storage: storage.path.clone(),
        from: &storage.key,
        to: &new,
        file,
        damage,
    };
    let changed = change_key(&change, Box::new(SystemDisk), Box::new(SystemRandomness));
    changed.map_err(|failure| match failure {
        ChangeFailure::Storage(failure) => not_open(&storage.path, failure).into(),
        ChangeFailure::Damaged(paths) => {
            let mut faults = Faults::default();
            for path in &paths {
                faults.push(damaged("key", path));
            }
            faults
        }
        ChangeFailure::AnotherChange => of_key("another-change").into(),
        ChangeFailure::File => not_a_key(),
        ChangeFailure::Full => unavailable("full", &storage.path).into(),
    })
}
