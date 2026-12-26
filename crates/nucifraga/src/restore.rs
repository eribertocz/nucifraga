//! `nucifraga restore`: brings back a backup, or what there was before one was brought (STO-4.10, STO-4.11).

use std::path::{Path, PathBuf};

use nucifraga_contracts::Code;
use nucifraga_ports::StoredPath;
use nucifraga_store::{
    Before, OpenFailure, Place, RestoreFailure, RestoreOrder, Restored, Resumed, keep, restore,
    shown_name, undo,
};

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::{CONFIGURATION, KEEP, Order, RESTORE, UNDO};
use crate::configuration::{Examined, STORAGE_PATH, Storage, examine};
use crate::inside::apart;
use crate::storage::{not_open, of_argument, outside, unavailable, written};
use crate::texts::{Language, Value, shortened};
use crate::verify::{does_not_serve, one_by_one};

/// Where it is kept, inside the storage.
const REPLACED: &str = "replaced";

/// The longest path of a configuration, as a shell takes it, that is said in an order: two of them go in one text.
const LONGEST_FILE: usize = 102;

/// In its place, if it does not fit.
const NOT_SAID: &str = "…";

/// Does an order of `restore` with the storage of a configuration, and gives the language of the configuration.
pub fn restored(configuration: &Path, order: &Order) -> (Answer, Option<Language>) {
    let examined = examine(configuration);
    let (faults, notes) = match carry_out(configuration, &examined, order) {
        Ok(notes) => (Faults::default(), notes),
        Err(faults) => (faults, Vec::new()),
    };
    (Answer::new(RESTORE, faults, notes), examined.language)
}

fn carry_out(
    configuration: &Path,
    examined: &Examined,
    order: &Order,
) -> Result<Vec<Note>, Faults> {
    let storage = examined.storage_to_restore()?;
    let places = examined.places();
    let refused = |failure| refused(configuration, &storage.path, failure);
    match order {
        Order::From { source, kept } => {
            apart(&[source], places.all())?;
            let place = Place::Storage {
                path: storage.path.clone(),
                kept: *kept,
            };
            bring(configuration, &storage, source, place)
        }
        Order::Apart { source, directory } => {
            apart(&[source, directory], places.all())?;
            bring(
                configuration,
                &storage,
                source,
                Place::Apart(directory.clone()),
            )
        }
        Order::Undo => {
            let undone = undo(storage.path.clone(), &storage.key, outside()?).map_err(refused)?;
            let mut notes = one_by_one("restore.undone-damaged", &undone.closed);
            notes.push(Note::new("restore.undone", Vec::new()));
            notes.extend(ended_first(undone.is_resumed));
            Ok(notes)
        }
        Order::Keep => {
            let resumed = keep(storage.path.clone(), outside()?).map_err(refused)?;
            let mut notes = vec![Note::new("restore.accepted", Vec::new())];
            notes.extend(ended_first(resumed));
            Ok(notes)
        }
    }
}

fn bring(
    configuration: &Path,
    storage: &Storage,
    source: &Path,
    place: Place,
) -> Result<Vec<Note>, Faults> {
    let directory: Option<PathBuf> = match &place {
        Place::Storage { .. } => None,
        Place::Apart(directory) => Some(directory.clone()),
    };
    let order = RestoreOrder {
        source: source.to_owned(),
        key: &storage.key,
        place,
    };
    let restored = restore(&order, outside()?);
    let restored = restored.map_err(|failure| match (failure, &directory) {
        (RestoreFailure::Backup(failure), _) => does_not_serve(source, failure),
        (failure, None) => refused(configuration, &storage.path, failure),
        (failure, Some(directory)) => refused_apart(configuration, directory, failure),
    })?;
    let Restored {
        at,
        damaged,
        is_resumed,
        before,
    } = restored;
    let mut notes = one_by_one("restore.damaged", &damaged);
    notes.push(Note::new("restore.done", vec![("date", Value::Date(at))]));
    notes.extend(said_of(before, configuration));
    if let Some(directory) = &directory {
        let path = vec![("path", written(directory))];
        notes.push(Note::new("restore.apart", path));
    }
    notes.extend(ended_first(is_resumed));
    Ok(notes)
}

/// What is said of the state of before.
fn said_of(before: Before, configuration: &Path) -> Option<Note> {
    let (key, size) = match before {
        Before::Nothing => return None,
        Before::Bytes(size) => ("restore.kept", Some(size)),
        Before::Unknown => ("restore.kept-unknown", None),
    };
    Some(Note::new(key, what_is_kept(configuration, size)))
}

fn ended_first(resumed: Resumed) -> Option<Note> {
    let is_resumed = resumed == Resumed::Restore;
    is_resumed.then(|| Note::new("restore.resumed", Vec::new()))
}

pub(crate) fn refused(configuration: &Path, storage: &Path, failure: RestoreFailure) -> Faults {
    let of_storage = |code, case, values| Fault::new(code, case, STORAGE_PATH, values);
    let fault = match failure {
        RestoreFailure::Backup(failure) => return does_not_serve(storage, failure),
        RestoreFailure::Storage(failure) => not_open(storage, failure),
        RestoreFailure::RestoredBefore => {
            let orders = ways_out(configuration).into();
            of_storage(Code::StoLocked, "restored-before", orders)
        }
        RestoreFailure::NothingKept => of_storage(Code::StoNothingKept, "", Vec::new()),
        RestoreFailure::NotEmpty => of_argument(Code::StoNotEmpty, "folder", storage),
        RestoreFailure::Full => unavailable("full", storage),
        RestoreFailure::Cut(inside) => {
            of_storage(Code::StoUnavailable, "restore-cut", cut(storage, inside))
        }
    };
    fault.into()
}

/// Of another directory, what the disk refuses is of what the person wrote.
pub(crate) fn refused_apart(
    configuration: &Path,
    directory: &Path,
    failure: RestoreFailure,
) -> Faults {
    match failure {
        RestoreFailure::Full => of_argument(Code::StoUnavailable, "full", directory).into(),
        RestoreFailure::Cut(inside) => {
            let about = shown_name(directory.as_os_str());
            let values = cut(directory, inside);
            Fault::new(Code::StoUnavailable, "restore-cut-apart", &about, values).into()
        }
        RestoreFailure::Storage(OpenFailure::Unavailable) => {
            of_argument(Code::StoUnavailable, "access", directory).into()
        }
        failure => refused(configuration, directory, failure),
    }
}

/// What fills the text of a restore that was left half done. Without a path inside, what was refused is the folder itself.
fn cut(folder: &Path, inside: Option<StoredPath>) -> Vec<(&'static str, Value)> {
    let inside = inside.map(|inside| Value::Written(inside.as_str().to_owned()));
    let inside = inside.unwrap_or_else(|| written(folder));
    vec![("path", written(folder)), ("inside", inside)]
}

/// What fills the text that says that the state of before is still there, with its size if it is known.
pub(crate) fn what_is_kept(configuration: &Path, size: Option<u64>) -> Vec<(&'static str, Value)> {
    let mut values = vec![("path", Value::Whole(REPLACED.to_owned()))];
    values.extend(size.map(|size| ("size", Value::Size(size))));
    values.extend(ways_out(configuration));
    values
}

/// The two orders that end it, ready to be copied (TXT-1.2). If the path of the configuration cannot be said as it is, or a
/// report would not admit the text with it (TXT-1.5), none is given: the order fails, and never works on another configuration.
fn ways_out(configuration: &Path) -> [(&'static str, Value); 2] {
    let as_it_is = configuration.to_str();
    let file = as_it_is.filter(|file| shortened(file) == *file).map(quoted);
    let file = file.filter(|file| file.chars().count() <= LONGEST_FILE);
    let file = file.unwrap_or_else(|| NOT_SAID.to_owned());
    [("undo", UNDO), ("keep", KEEP)].map(|(name, option)| {
        let order = format!("nucifraga {RESTORE} {option} {CONFIGURATION} {file}");
        (name, Value::Whole(order))
    })
}

/// A path as whoever copies it has to write it: between quotes, if the shell would take part of it for something else.
fn quoted(path: &str) -> String {
    let is_plain = |one: char| {
        one.is_alphanumeric() || "/._-:+@%,=".contains(one) || (cfg!(windows) && one == '\\')
    };
    if !path.is_empty() && path.chars().all(is_plain) {
        path.to_owned()
    } else if cfg!(windows) {
        format!("\"{path}\"")
    } else {
        format!("'{}'", path.replace('\'', "'\\''"))
    }
}
