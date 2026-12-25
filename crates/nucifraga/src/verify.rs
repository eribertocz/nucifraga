//! `nucifraga verify-backup`: whether a backup is complete and unaltered (STO-4.2). It only reads, and needs no configuration.

use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_ports::StoredPath;
use nucifraga_store::{SystemDisk, VerifyFailure, verify};

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::VERIFY_BACKUP;
use crate::storage::{damaged, not_expected, of_argument};
use crate::texts::Value;

/// How many things are told one by one, in the errors or in the notes. One more says how many are left (STO-4.2).
const MOST_TOLD: usize = 990;

/// Checks the backup of a folder.
pub fn verify_backup(source: &Path) -> Answer {
    let (faults, notes) = match verify(source, Box::new(SystemDisk)) {
        Ok(verified) => {
            let mut notes = already_damaged("verify.damaged", &verified.damaged);
            let date = vec![("date", Value::Date(verified.at))];
            notes.push(Note::new("verify.ok", date));
            (Faults::default(), notes)
        }
        Err(failure) => (does_not_serve(source, failure), Vec::new()),
    };
    Answer::new(VERIFY_BACKUP, faults, notes)
}

/// Why a backup does not serve.
pub(crate) fn does_not_serve(source: &Path, failure: VerifyFailure) -> Faults {
    match failure {
        VerifyFailure::NoFolder => not_expected(source, "source").into(),
        VerifyFailure::Newer => Fault::new(Code::DelStateNewer, "", "", Vec::new()).into(),
        VerifyFailure::Unavailable => of_argument(Code::StoUnavailable, "access", source).into(),
        VerifyFailure::Damaged(paths) => {
            first_ones(&paths, "more", |path| damaged("in-a-backup", path))
        }
    }
}

/// The error of each one of these and, if there are too many, one with this text that says how many are left.
pub(crate) fn first_ones<T>(all: &[T], more: &str, fault: impl Fn(&T) -> Fault) -> Faults {
    let mut faults = Faults::default();
    for one in all.iter().take(MOST_TOLD) {
        faults.push(fault(one));
    }
    if let Some(count) = left(all) {
        faults.push(Fault::new(Code::StoDamaged, more, "", count));
    }
    faults
}

/// How many there are beyond those that are told, if there are more.
fn left<T>(all: &[T]) -> Option<Vec<(&'static str, Value)>> {
    let left = all.len().saturating_sub(MOST_TOLD);
    (left > 0).then(|| vec![("count", Value::Whole(left.to_string()))])
}

/// One note with this text for each thing that was damaged.
pub(crate) fn already_damaged(key: &'static str, paths: &[StoredPath]) -> Vec<Note> {
    let whole = |path: &StoredPath| vec![("path", Value::Whole(path.as_str().to_owned()))];
    let first = paths.iter().take(MOST_TOLD);
    let mut notes: Vec<Note> = first.map(|path| Note::new(key, whole(path))).collect();
    notes.extend(left(paths).map(|count| Note::new("notes.more", count)));
    notes
}
