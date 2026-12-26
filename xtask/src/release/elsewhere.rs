//! What the orders that pack answer where nothing is packed: they are only of Linux.

use std::path::Path;

use super::Release;
use crate::problem::Problem;
use crate::repository::Repository;

pub(super) fn assemble(
    _repository: &Repository,
    _release: &Release,
    _builds: &Path,
    _folder: &Path,
) -> Result<(), Problem> {
    Err(only_on_linux("assemble"))
}

pub(super) fn images(_release: &Release, _from: &Path, _to: &Path) -> Result<(), Problem> {
    Err(only_on_linux("images"))
}

pub(super) fn contain(
    _repository: &Repository,
    _release: &Release,
    _folder: &Path,
) -> Result<(), Problem> {
    Err(only_on_linux("contain"))
}

fn only_on_linux(order: &str) -> Problem {
    Problem::new(order, "only on Linux, whose programs pack the versions")
}
