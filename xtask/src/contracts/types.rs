//! The types of `nucifraga-contracts`, generated from the schemas (CON-1.3). `cargo xtask types` writes them.

mod code;
mod document;
mod model;
mod names;
mod parts;
mod rustfmt;
mod shared;
mod sources;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use super::read_schemas;
use crate::finding::{Difference, Finding};
use crate::problem::Problem;
use crate::repository::Repository;
use model::Model;
use shared::Shared;

const OWNER: &str = "crates/nucifraga-contracts/Cargo.toml";
const ROOT: &str = "crates/nucifraga-contracts/src/types.rs";
const INSIDE: &str = "crates/nucifraga-contracts/src/types/";
/// For the tests of the types.
const SOURCES: &str = "crates/nucifraga-contracts/src/tests/contracts.json";
/// Where the types are, and what makes them.
const MAKERS: [&str; 2] = ["crates/nucifraga-contracts/", "xtask/src/contracts/"];
const HEAD: &str =
    "Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).";

/// Each file by its path.
type Files = BTreeMap<String, String>;

/// The schemas are of the specification and change first, alone. So types that are not theirs stop only a change of the
/// code that touches them (FLU-1.2). `files` are those of the change.
pub(crate) fn compare_types(
    repository: &Repository,
    files: &[String],
) -> Result<Vec<Difference>, Problem> {
    if !repository.exists(OWNER) {
        return Ok(Vec::new());
    }
    let of_types = |file: &String| MAKERS.iter().any(|folder| file.starts_with(folder));
    let touched = files.iter().any(of_types);
    let difference = |place: &str, reason: String| Difference {
        finding: Finding::new("CON-1.3", place, reason),
        touched,
    };
    let wanted = match generate(repository) {
        Ok(wanted) => wanted,
        Err(problem) => {
            let reason = format!("the types cannot be generated: {problem}");
            return Ok(vec![difference(INSIDE, reason)]);
        }
    };
    let mut paths: BTreeSet<String> = present(repository)?.into_iter().collect();
    paths.extend(wanted.keys().cloned());
    let mut differences = Vec::new();
    for path in paths {
        let found = repository.exists(&path).then(|| repository.read(&path));
        if wanted.get(&path) != found.transpose()?.as_ref() {
            let reason = "it is not what the schemas say: run `cargo xtask types`";
            differences.push(difference(&path, reason.to_owned()));
        }
    }
    Ok(differences)
}

/// Writes the types again, and deletes those that no schema has any more.
pub(crate) fn write_types(repository: &Repository) -> Result<(), Problem> {
    let wanted = generate(repository)?;
    for path in present(repository)? {
        if !wanted.contains_key(&path) {
            fs::remove_file(repository.root().join(&path))
                .map_err(|error| Problem::new(&path, error))?;
        }
    }
    for (path, content) in wanted {
        let whole = repository.root().join(&path);
        let folder = whole.parent().unwrap_or(repository.root());
        fs::create_dir_all(folder)
            .and_then(|()| fs::write(&whole, content))
            .map_err(|error| Problem::new(&path, error))?;
    }
    Ok(())
}

/// The files of the types that there are.
fn present(repository: &Repository) -> Result<Vec<String>, Problem> {
    let mut files = repository.files()?;
    files.retain(|path| path == ROOT || path == SOURCES || path.starts_with(INSIDE));
    Ok(files)
}

fn generate(repository: &Repository) -> Result<Files, Problem> {
    let schemas = read_schemas(repository)?;
    let models: Vec<Model> = schemas.iter().map(Model::read).collect::<Result<_, _>>()?;
    let shared = Shared::among(&models)?;
    let mut modules = BTreeMap::from([("shared".to_owned(), shared.code())]);
    for model in &models {
        let module = model.module();
        let before = modules.insert(module.clone(), document::code(model, &models, &shared)?);
        if before.is_some() {
            let reason = format!("its types would be those of another contract, `{module}`");
            return Err(Problem::new(&model.contract, reason));
        }
    }
    let root = modules
        .iter()
        .map(|(name, code)| format!("/// {}\npub mod {name};", code.about));
    let root: Vec<String> = root.collect();
    let mut files = Files::from([(ROOT.to_owned(), file(&root.join("\n"))?)]);
    for (name, code) in &modules {
        files.insert(format!("{INSIDE}{name}.rs"), file(&code.text())?);
    }
    files.insert(SOURCES.to_owned(), sources::write(repository, &schemas)?);
    Ok(files)
}

fn file(code: &str) -> Result<String, Problem> {
    rustfmt::format(&format!("//! {HEAD}\n\n{code}\n"))
}

#[cfg(test)]
mod tests;
