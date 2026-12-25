//! `nucifraga keys`: makes the keys that an administrator keeps (FMT-5.5), and changes that of the storage (FMT-5.4).

use std::io::ErrorKind;
use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_ports::StoredPath;
use nucifraga_store::{
    ChangeFailure, Damage, KeyChange, OpenFailure, SystemDisk, SystemRandomness, change_key,
    new_key_files,
};

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::{KEYS_CHANGE, KEYS_NEW};
use crate::configuration::{STORAGE_KEY, STORAGE_PATH, Storage, examine, installation_key};
use crate::texts::{Language, Value};

/// Makes both files in a folder.
pub fn new(folder: &Path) -> Answer {
    let written = folder.to_string_lossy();
    let path = || vec![("path", Value::Written(written.clone().into_owned()))];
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
    let changed = changed.and_then(|storage| change_storage(&storage, file, damage));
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

fn change_storage(storage: &Storage, file: &Path, damage: Damage) -> Result<(), Faults> {
    let new = installation_key(file).ok_or_else(|| not_a_key(file))?;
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
        ChangeFailure::File => not_a_key(file),
        ChangeFailure::Full => unavailable("full", &storage.path).into(),
    })
}

/// Why a storage does not open.
fn not_open(storage: &Path, failure: OpenFailure) -> Fault {
    match failure {
        OpenFailure::Locked => Fault::new(Code::StoLocked, "", STORAGE_PATH, Vec::new()),
        OpenFailure::Newer => Fault::new(Code::DelStateNewer, "", "", Vec::new()),
        // Without it, the folder is not of a storage.
        OpenFailure::Damaged(path) if path.as_str() == "format" => damaged("folder", &path),
        OpenFailure::Damaged(path) => damaged("item", &path),
        OpenFailure::Key => of_key(""),
        OpenFailure::KeyHalfChanged => of_key("half-changed"),
        OpenFailure::KindOfDisk => unavailable("kind-of-disk", storage),
        OpenFailure::Unavailable => unavailable("access", storage),
    }
}

fn of_key(case: &str) -> Fault {
    Fault::new(Code::StoKey, case, STORAGE_KEY, Vec::new())
}

fn damaged(case: &str, path: &StoredPath) -> Fault {
    let values = vec![("path", Value::Whole(path.as_str().to_owned()))];
    Fault::new(Code::StoDamaged, case, "", values).of_stored(path)
}

fn unavailable(case: &str, storage: &Path) -> Fault {
    let path = Value::Written(storage.to_string_lossy().into_owned());
    Fault::new(
        Code::StoUnavailable,
        case,
        STORAGE_PATH,
        vec![("path", path)],
    )
}

/// The file that somebody gives as the new key.
fn not_a_key(file: &Path) -> Faults {
    let file = file.to_string_lossy();
    let values = vec![
        ("path", Value::Written(file.clone().into_owned())),
        ("admitted", Value::Text("argument.new-key-file".to_owned())),
    ];
    Fault::new(Code::DelCommand, "file", &file, values).into()
}
