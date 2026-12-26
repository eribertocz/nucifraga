//! `nucifraga backup`: a copy of all that is kept, with the service running or not (STO-4.1, STO-4.12).

use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_ports::StoredPath;
use nucifraga_store::{BackupFailure, BackupOrder, Damage, Made, OpenFailure, Unfit, back_up};

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::BACKUP;
use crate::configuration::{Examined, examine};
use crate::inside::apart;
use crate::storage::{damaged, not_open, of_argument, outside, written};
use crate::texts::{Language, Value};
use crate::verify::{first_ones, one_by_one};

/// Copies the storage of a configuration to a folder, and gives the language of the configuration.
pub fn backup(
    configuration: &Path,
    destination: &Path,
    damage: Damage,
) -> (Answer, Option<Language>) {
    let examined = examine(configuration);
    let (faults, notes) = match make(&examined, destination, damage) {
        Ok(made) => (Faults::default(), sentences(destination, &made, damage)),
        Err(refused) => refused,
    };
    (Answer::new(BACKUP, faults, notes), examined.language)
}

/// Why it was not made, and what is said besides.
pub(crate) type Refused = (Faults, Vec<Note>);

fn make(examined: &Examined, destination: &Path, damage: Damage) -> Result<Made, Refused> {
    let alone = |faults| (faults, Vec::new());
    let storage = examined.storage().map_err(alone)?;
    apart(&[destination], examined.places().all()).map_err(alone)?;
    let order = BackupOrder {
        storage: storage.path.clone(),
        key: &storage.key,
        destination: destination.to_owned(),
        damage,
    };
    let outside = outside().map_err(|fault| alone(fault.into()))?;
    back_up(&order, outside).map_err(|failure| why(&storage.path, destination, failure))
}

/// Why there is no backup, and whether something of it is left.
pub(crate) fn why(storage: &Path, destination: &Path, failure: BackupFailure) -> Refused {
    let faults = match failure {
        BackupFailure::Left { reason, files } => {
            let (faults, _) = why(storage, destination, *reason);
            return (faults, one_by_one("backup.left", &files));
        }
        BackupFailure::Storage(failure) => {
            let path = match &failure {
                OpenFailure::Refused(path) | OpenFailure::Restoring(path) => Some(path.clone()),
                _ => None,
            };
            let fault = not_open(storage, failure);
            // The path inside the storage of what could not be read (OPS-1.3).
            match path {
                Some(path) => fault.of_stored(&path).into(),
                None => fault.into(),
            }
        }
        BackupFailure::Unfit(unfit) => first_ones(&unfit, "more-backing-up", |one| match one {
            Unfit::Essential(path) => damaged("backing-up-essential", path),
            Unfit::Damaged(path) => damaged("while-backing-up", path),
            Unfit::Refused(path) => not_read("backing-up", path),
            Unfit::RefusedEssential(path) => not_read("backing-up-essential", path),
        }),
        BackupFailure::NotEmpty => of_argument(Code::StoNotEmpty, "folder", destination).into(),
        BackupFailure::Full => of_argument(Code::StoUnavailable, "backup-full", destination).into(),
        BackupFailure::Destination => {
            of_argument(Code::StoUnavailable, "access", destination).into()
        }
    };
    (faults, Vec::new())
}

fn not_read(case: &str, path: &StoredPath) -> Fault {
    let values = vec![("path", Value::Whole(path.as_str().to_owned()))];
    Fault::new(Code::StoUnavailable, case, "", values).of_stored(path)
}

fn sentences(destination: &Path, made: &Made, damage: Damage) -> Vec<Note> {
    let place = vec![
        ("path", written(destination)),
        ("size", Value::Size(made.size)),
    ];
    let mut sentences = one_by_one("backup.not-copied", &made.not_copied);
    sentences.push(Note::new("backup.done", place));
    sentences.push(Note::new("backup.key", Vec::new()));
    if damage == Damage::Stays && made.damaged > 0 {
        let count = Value::Whole(made.damaged.to_string());
        sentences.push(Note::new("backup.with-damage", vec![("count", count)]));
    }
    sentences
}
