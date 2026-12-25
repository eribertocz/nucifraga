//! `nucifraga backup`: a copy of all that is kept, with the service running or not (STO-4.1, STO-4.12).

use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_store::{BackupFailure, BackupOrder, Damage, Made, Unfit, back_up};

use crate::answer::{Answer, Faults, Note};
use crate::commands::BACKUP;
use crate::configuration::{Examined, examine};
use crate::inside::apart;
use crate::storage::{damaged, not_open, of_argument, outside, unavailable, written};
use crate::texts::{Language, Value};

/// Copies the storage of a configuration to a folder, and gives the language of the configuration.
pub fn backup(
    configuration: &Path,
    destination: &Path,
    damage: Damage,
) -> (Answer, Option<Language>) {
    let examined = examine(configuration);
    let (faults, notes) = match make(&examined, destination, damage) {
        Ok(made) => (Faults::default(), sentences(destination, &made, damage)),
        Err(faults) => (faults, Vec::new()),
    };
    (Answer::new(BACKUP, faults, notes), examined.language)
}

fn make(examined: &Examined, destination: &Path, damage: Damage) -> Result<Made, Faults> {
    let storage = examined.storage()?;
    apart(&[destination], &examined.places())?;
    let order = BackupOrder {
        storage: storage.path.clone(),
        key: &storage.key,
        destination: destination.to_owned(),
        damage,
    };
    back_up(&order, outside()?).map_err(|failure| match failure {
        BackupFailure::Storage(failure) => not_open(&storage.path, failure).into(),
        BackupFailure::Unfit(unfit) => {
            let mut faults = Faults::default();
            for one in &unfit {
                faults.push(match one {
                    Unfit::Essential(path) => damaged("backing-up-essential", path),
                    Unfit::Damaged(path) => damaged("while-backing-up", path),
                    Unfit::Refused(path) => unavailable("access", Path::new(path.as_str())),
                });
            }
            faults
        }
        BackupFailure::NotEmpty => of_argument(Code::StoNotEmpty, "folder", destination).into(),
        BackupFailure::Full => of_argument(Code::StoUnavailable, "backup-full", destination).into(),
        BackupFailure::Destination => {
            of_argument(Code::StoUnavailable, "access", destination).into()
        }
    })
}

fn sentences(destination: &Path, made: &Made, damage: Damage) -> Vec<Note> {
    let place = vec![
        ("path", written(destination)),
        ("size", Value::Size(made.size)),
    ];
    let mut sentences = vec![
        Note::new("backup.done", place),
        Note::new("backup.key", Vec::new()),
    ];
    if damage == Damage::Stays && made.damaged > 0 {
        let count = Value::Whole(made.damaged.to_string());
        sentences.push(Note::new("backup.with-damage", vec![("count", count)]));
    }
    sentences
}
