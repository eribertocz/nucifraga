//! `nucifraga verify-backup`: whether a backup is complete and unaltered (STO-4.2). It only reads, and needs no configuration.

use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_ports::StoredPath;
use nucifraga_store::{SystemDisk, VerifyFailure, verify};

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::VERIFY_BACKUP;
use crate::storage::{damaged, not_expected, of_argument};
use crate::texts::Value;

/// How many notes there may be before the sentences of the end, without the one that counts the others (STO-4.2).
const MOST_NOTES: usize = 990;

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
        VerifyFailure::Damaged { first, more } => {
            let mut faults = Faults::default();
            for path in &first {
                faults.push(damaged("in-a-backup", path));
            }
            if more > 0 {
                let count = vec![("count", Value::Whole(more.to_string()))];
                faults.push(Fault::new(Code::StoDamaged, "more", "", count));
            }
            faults
        }
    }
}

/// One note with this text for each thing that was damaged.
pub(crate) fn already_damaged(key: &'static str, paths: &[StoredPath]) -> Vec<Note> {
    let whole = |path: &StoredPath| vec![("path", Value::Whole(path.as_str().to_owned()))];
    let first = paths.iter().take(MOST_NOTES);
    let mut notes: Vec<Note> = first.map(|path| Note::new(key, whole(path))).collect();
    match paths.len().saturating_sub(MOST_NOTES) {
        0 => {}
        more => {
            let count = Value::Whole(more.to_string());
            notes.push(Note::new("notes.more", vec![("count", count)]));
        }
    }
    notes
}
