//! What packs a version and starts its image: only on Linux, with `tar`, `gzip`, `zip`, `sha256sum`, `chmod`, `skopeo` and
//! `docker`. It is one job of the release, and this folder is the boundary: elsewhere its three orders answer that they are
//! only of Linux.

mod archive;
mod assembly;
mod components;
mod container;
mod image;
mod image_list;
mod licenses;
mod names;
mod sheet;
mod tools;

use std::path::Path;

use super::Release;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

/// What goes with every copy of the program: its licence, and the notices of what it has inside.
const PAPERS: [&str; 2] = ["LICENSE", "NOTICES"];

/// Writes every file of the version from the builds of all the systems.
pub(super) fn assemble(
    repository: &Repository,
    release: &Release,
    builds: &Path,
    folder: &Path,
) -> Result<(), Problem> {
    let work = repository.root().join("target").join("release-work");
    let instant = instant(repository)?;
    assembly::assemble(repository, release, instant, builds, &work, folder)
}

/// Joins the images of all the processors under one name.
pub(super) fn images(release: &Release, from: &Path, to: &Path) -> Result<(), Problem> {
    image_list::join(release, from, to)
}

/// Starts the image of this computer.
pub(super) fn contain(
    repository: &Repository,
    release: &Release,
    folder: &Path,
) -> Result<(), Problem> {
    let work = repository.root().join("target").join("release-image");
    container::try_image(release, folder, &work)
}

/// The instant of the commit, in seconds. Everything that is packed has it, so that packing twice gives the same.
fn instant(repository: &Repository) -> Result<u64, Problem> {
    let said = process::read(&mut repository.git(["show", "-s", "--format=%ct", "HEAD"]))?;
    let instant = said.trim().parse();
    instant.map_err(|error| Problem::new("the instant of the commit", error))
}

#[cfg(test)]
mod tests;
