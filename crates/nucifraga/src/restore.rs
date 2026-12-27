//! `nucifraga restore`: brings back a backup, or what there was before one was brought (STO-4.10, STO-4.11).

use std::path::{Path, PathBuf};

use nucifraga_contracts::Code;
use nucifraga_ports::StoredPath;
use nucifraga_store::{
    Accepted, Before, Moment, OpenFailure, Place, RestoreFailure, RestoreOrder, Restored, Resumed,
    Undone, Unrestored, keep, legible_path, restore, undo,
};

use crate::answer::{Answer, Fault, Faults, Note};
use crate::backup::Refused;
use crate::commands::{CONFIGURATION, KEEP, Order, RESTORE, UNDO};
use crate::configuration::{Examined, STORAGE_PATH, Storage, examine};
use crate::inside::apart;
use crate::storage::{
    damaged, not_open, of_argument, outside, refused_inside, shown, unavailable, values_inside,
    written,
};
use crate::texts::{Language, Value, shortened};
use crate::verify::{does_not_serve, one_by_one};

/// Where it is kept, inside the storage.
pub(crate) const REPLACED: &str = "replaced";

/// The errors that say that nothing was touched or changed, of those that an order may give once it ended an earlier restore.
const NOTHING_TOUCHED: [&str; 11] = [
    "nuc_del_command.file",
    "nuc_del_state_newer",
    "nuc_sto_damaged.folder",
    "nuc_sto_damaged.in-a-backup",
    "nuc_sto_damaged.item",
    "nuc_sto_key",
    "nuc_sto_key.one-key",
    "nuc_sto_locked.restored-before",
    "nuc_sto_not_empty.folder",
    "nuc_sto_nothing_kept",
    "nuc_sto_unavailable.not-accepted",
];

/// The longest path of a configuration, as a shell takes it, that is said in an order: two of them go in one text.
const LONGEST_FILE: usize = 102;

/// In its place, if it does not fit.
const NOT_SAID: &str = "…";

/// Does an order of `restore` with the storage of a configuration, and gives the language of the configuration.
pub fn restored(configuration: &Path, order: &Order) -> (Answer, Option<Language>) {
    let examined = examine(configuration);
    let carried_out = carry_out(configuration, &examined, order);
    let (faults, notes) =
        carried_out.map_or_else(|refused| refused, |notes| (Faults::default(), notes));
    (Answer::new(RESTORE, faults, notes), examined.language)
}

fn carry_out(
    configuration: &Path,
    examined: &Examined,
    order: &Order,
) -> Result<Vec<Note>, Refused> {
    let storage = examined.storage_to_restore().map_err(alone)?;
    let places = examined.places();
    let outside = || outside().map_err(|fault| alone(fault.into()));
    let refused = |unrestored| {
        let folder = In::Storage(&storage.path);
        not_restored(configuration, &storage.path, folder, unrestored)
    };
    match order {
        Order::From { source, kept } => {
            apart(&[source], places.all()).map_err(alone)?;
            let place = Place::Storage {
                path: storage.path.clone(),
                kept: *kept,
            };
            bring(configuration, &storage, source, place)
        }
        Order::Apart { source, directory } => {
            apart(&[source, directory], places.all()).map_err(alone)?;
            bring(
                configuration,
                &storage,
                source,
                Place::Apart(directory.clone()),
            )
        }
        Order::Undo => {
            let undone = undo(storage.path.clone(), &storage.key, outside()?).map_err(refused)?;
            Ok(said_of_undone(&storage.path, undone))
        }
        Order::Keep => {
            let accepted = keep(storage.path.clone(), outside()?).map_err(refused)?;
            Ok(said_of_accepted(&storage.path, accepted))
        }
    }
}

fn bring(
    configuration: &Path,
    storage: &Storage,
    source: &Path,
    place: Place,
) -> Result<Vec<Note>, Refused> {
    let directory: Option<PathBuf> = match &place {
        Place::Storage { .. } => None,
        Place::Apart(directory) => Some(directory.clone()),
    };
    let order = RestoreOrder {
        source: source.to_owned(),
        key: &storage.key,
        place,
    };
    let outside = outside().map_err(|fault| alone(fault.into()))?;
    let folder = directory
        .as_deref()
        .map_or(In::Storage(&storage.path), In::Apart);
    match restore(&order, outside) {
        Ok(restored) => Ok(said_of_restored(configuration, folder, restored)),
        Err(unrestored) => Err(not_restored(configuration, source, folder, unrestored)),
    }
}

/// Where a backup is restored.
#[derive(Clone, Copy)]
pub(crate) enum In<'a> {
    /// In the place of the storage.
    Storage(&'a Path),
    /// In another directory.
    Apart(&'a Path),
}

/// Why an order was not done, and that an earlier restore was ended first if it was so, with what is left of it.
pub(crate) fn not_restored(
    configuration: &Path,
    source: &Path,
    folder: In<'_>,
    unrestored: Unrestored,
) -> Refused {
    let faults = match (unrestored.reason, folder) {
        (RestoreFailure::Backup(failure), _) => does_not_serve(source, failure),
        (failure, In::Storage(storage)) => refused(configuration, storage, failure),
        (failure, In::Apart(directory)) => refused_apart(configuration, directory, failure),
    };
    let faults = match unrestored.is_resumed {
        Resumed::Nothing => faults,
        Resumed::Restore => faults.saying_instead(&NOTHING_TOUCHED, "restore.earlier"),
    };
    let (In::Storage(path) | In::Apart(path)) = folder;
    let left = not_deleted(path, unrestored.left);
    (
        faults,
        left.chain(ended_first(unrestored.is_resumed)).collect(),
    )
}

pub(crate) fn said_of_restored(
    configuration: &Path,
    folder: In<'_>,
    restored: Restored,
) -> Vec<Note> {
    let mut notes = one_by_one("restore.damaged", &restored.damaged);
    let date = vec![("date", Value::Date(restored.at))];
    notes.push(Note::new("restore.done", date));
    notes.extend(said_of(restored.before, configuration));
    let (In::Storage(path) | In::Apart(path)) = folder;
    if matches!(folder, In::Apart(_)) {
        notes.push(Note::new("restore.apart", vec![("path", written(path))]));
    }
    notes.extend(not_deleted(path, restored.left));
    notes.extend(ended_first(restored.is_resumed));
    notes
}

pub(crate) fn said_of_undone(storage: &Path, undone: Undone) -> Vec<Note> {
    let mut notes = one_by_one("restore.undone-damaged", &undone.closed);
    notes.push(Note::new("restore.undone", Vec::new()));
    notes.extend(not_deleted(storage, undone.left));
    notes.extend(ended_first(undone.is_resumed));
    notes
}

pub(crate) fn said_of_accepted(storage: &Path, accepted: Accepted) -> Vec<Note> {
    let mut notes = vec![Note::new("restore.accepted", Vec::new())];
    notes.extend(not_deleted(storage, accepted.left));
    notes.extend(ended_first(accepted.is_resumed));
    notes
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

/// The faults of what refuses an order before it begins, which has no notes.
fn alone(faults: Faults) -> Refused {
    (faults, Vec::new())
}

/// The notes on what is no longer needed and stays there.
fn not_deleted(folder: &Path, left: Vec<StoredPath>) -> impl Iterator<Item = Note> {
    let left = left.into_iter();
    left.map(|one| Note::new("restore.left", values_inside(folder, Some(one))))
}

/// That one that had been cut was ended, also if what was asked for then fails (STO-4.11).
fn ended_first(resumed: Resumed) -> Vec<Note> {
    match resumed {
        Resumed::Nothing => Vec::new(),
        Resumed::Restore => vec![Note::new("restore.resumed", Vec::new())],
    }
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
        RestoreFailure::Refused(moment, inside) => {
            let case = match moment {
                Moment::NotRestored => "not-restored",
                Moment::NotBegun => "not-begun",
                Moment::Cut => "restore-cut",
                Moment::NotCertain => "not-certain",
                Moment::NotAccepted => "not-accepted",
            };
            refused_inside(case, storage, inside)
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
        RestoreFailure::Refused(moment, inside) => {
            let case = match moment {
                Moment::Cut => "restore-cut-apart",
                Moment::NotCertain => "not-certain-apart",
                // There nothing is accepted, and no other restore goes before.
                Moment::NotRestored | Moment::NotBegun | Moment::NotAccepted => {
                    "not-restored-apart"
                }
            };
            let about = shown(directory);
            let values = values_inside(directory, inside);
            Fault::new(Code::StoUnavailable, case, &about, values).into()
        }
        // Another directory serves: nothing has to be put in the configuration.
        RestoreFailure::Storage(OpenFailure::Damaged(path) | OpenFailure::LeftByRestore(path)) => {
            damaged("item", &path).into()
        }
        failure => refused(configuration, directory, failure),
    }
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
    let file = as_it_is
        .filter(|file| shortened(file) == *file && legible_path(file) == *file)
        .map(quoted);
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
