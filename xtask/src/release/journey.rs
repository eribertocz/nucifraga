//! What a person lives with a version: it is installed, copied, upgraded and brought back, only with the commands of the
//! release sheet (DEL-3.2, DEL-4.6).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::files::{empty, problem, read, write};
use super::installation::Installation;
use super::platforms::PROGRAM;
use crate::problem::Problem;

/// Goes from one program to the other and back, in a folder that it empties. Both may be the same. It fails at the first
/// step that does not end well.
pub(super) fn travel(folder: &Path, sheet: Value, from: &Path, next: &Path) -> Result<(), Problem> {
    // Each command begins in the folder of the installation.
    let whole = |path: &Path| std::path::absolute(path).map_err(|error| problem(path, error));
    let (folder, from, next) = (&whole(folder)?, &whole(from)?, &whole(next)?);
    let installation = Installation::new(empty(folder)?, sheet)?;
    let storage = folder.join("storage");
    let backup = folder.join("backup");

    says_its_name(&installation, from)?;
    installation.run(from, "check_configuration")?;
    let running = installation.start(from)?;
    installation.run_with(from, "backup", &backup)?;
    installation.stop(running)?;
    installation.run_with(from, "verify_backup", &backup)?;
    let before = kept(&storage)?;

    // The next version reads what the earlier one wrote.
    says_its_name(&installation, next)?;
    installation.run(next, "check_configuration")?;
    let running = installation.start(next)?;
    installation.stop(running)?;
    let name = storage.join("installation");
    let upgraded = read(&name)?;
    if before
        .iter()
        .all(|(path, content)| *path != name || *content != upgraded)
    {
        return Err(problem(&name, "the upgrade made another installation"));
    }

    // Something that only the next one would write, and that the way back has to take away.
    write(
        &storage.join("keys").join("_").join("of-the-next"),
        "invented",
    )?;
    installation.run_with(from, "restore", &backup)?;
    let after = kept(&storage)?;
    if before != after {
        let differs = before
            .iter()
            .chain(&after)
            .find(|one| !(before.contains(one) && after.contains(one)));
        let place = differs.map_or(storage.as_path(), |(path, _)| path.as_path());
        return Err(problem(place, "it is not as in the backup"));
    }
    let running = installation.start(from)?;
    installation.stop(running)
}

fn says_its_name(installation: &Installation, program: &Path) -> Result<(), Problem> {
    let said = installation.run(program, "version")?;
    let named = said
        .strip_prefix(PROGRAM)
        .is_some_and(|rest| rest.starts_with(' '));
    named
        .then_some(())
        .ok_or_else(|| Problem::new("version", format!("it says `{}`", said.trim())))
}

/// Every file of the storage that a backup copies, with its content. The lock, the reserve and what a restore leaves apart
/// are of this computer.
fn kept(storage: &Path) -> Result<Vec<(PathBuf, Vec<u8>)>, Problem> {
    let mut files = Vec::new();
    let mut waiting = vec![storage.to_owned()];
    while let Some(folder) = waiting.pop() {
        for entry in fs::read_dir(&folder).map_err(|error| problem(&folder, error))? {
            let path = entry.map_err(|error| problem(&folder, error))?.path();
            let apart = ["lock", "replaced", "reserve"]
                .iter()
                .any(|name| path == storage.join(name));
            if apart {
                continue;
            }
            if path.is_dir() {
                waiting.push(path);
            } else {
                let content = read(&path)?;
                files.push((path, content));
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests;
