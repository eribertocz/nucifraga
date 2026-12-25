//! Whether a folder or a file is inside another one, once links are followed (STO-4.14).

use std::io;
use std::path::{Component, Path, PathBuf, absolute};

use nucifraga_contracts::Code;

use crate::answer::Faults;
use crate::configuration::Places;
use crate::storage::of_argument;

/// Whether the places that a command was given are apart from each other and from those of the configuration.
///
/// # Errors
///
/// One is inside another, or holds it.
pub(crate) fn apart(given: &[&Path], places: &Places) -> Result<(), Faults> {
    let known = places.folders.iter().chain(&places.keys);
    let known: Vec<&Path> = known.map(PathBuf::as_path).collect();
    let mut faults = Faults::default();
    for (number, place) in given.iter().enumerate() {
        let before = given.iter().take(number);
        let mut others = before.chain(&known);
        if others.any(|other| are_together(place, other)) {
            faults.push(of_argument(Code::DelCommand, "inside", place));
        }
    }
    if faults.count() == 0 {
        Ok(())
    } else {
        Err(faults)
    }
}

/// Whether one is the other or is inside it, as they are written or as the system finds them.
pub(crate) fn are_together(one: &Path, other: &Path) -> bool {
    let [one, other] = [one, other].map(|path| [as_written(path), followed(path)]);
    let mut pairs = one.iter().zip(&other);
    pairs.any(|pair| match pair {
        (Some(one), Some(other)) => one.starts_with(other) || other.starts_with(one),
        _ => false,
    })
}

/// Nothing, if it goes up: then only the system knows where it leads.
fn as_written(path: &Path) -> Option<PathBuf> {
    let path = absolute(path).ok()?;
    let goes_up = path.components().any(|one| one == Component::ParentDir);
    (!goes_up).then_some(path)
}

/// Without links. Of what does not exist yet, the folder where it would be.
fn followed(path: &Path) -> Option<PathBuf> {
    let path = absolute(path).ok()?;
    match path.canonicalize() {
        Err(missing) if missing.kind() == io::ErrorKind::NotFound => {
            Some(followed(path.parent()?)?.join(path.file_name()?))
        }
        found => found.ok(),
    }
}
