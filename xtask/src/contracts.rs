//! The contracts: their schemas, their examples and the types that the code has of them (CON-1, CON-2).

mod example;
mod limits;
mod listed;
mod published;
mod types;

use serde_json::Value;

use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;
use example::examples;

pub(crate) use types::{compare_types, write_types};

const FOLDER: &str = "contracts/schemas/";
const ENDING: &str = ".schema.json";

/// A schema of the folder.
struct Schema {
    path: String,
    /// The name of its contract, as `nucifraga.error`.
    contract: String,
    /// Its major version, which its file says.
    major: u64,
    content: Value,
}

impl Schema {
    /// The name of its file, and of the folder of its examples.
    fn name(&self) -> String {
        format!("{}-{}", self.contract, self.major)
    }
}

pub(crate) fn check_contracts(repository: &Repository) -> Result<Vec<Finding>, Problem> {
    let schemas = read_schemas(repository)?;
    let mut findings = published::check(repository)?;
    findings.extend(schemas.iter().flat_map(limits::check));
    findings.extend(listed::check(repository, &schemas)?);
    Ok(findings)
}

/// Every schema, in the order of its path. It fails if one is not JSON or its file does not say its contract and its
/// major version.
fn read_schemas(repository: &Repository) -> Result<Vec<Schema>, Problem> {
    let files = repository.files()?;
    let inside = files.iter().filter(|path| path.starts_with(FOLDER));
    inside.map(|path| read_schema(repository, path)).collect()
}

fn read_schema(repository: &Repository, path: &str) -> Result<Schema, Problem> {
    let name = path
        .strip_prefix(FOLDER)
        .and_then(|name| name.strip_suffix(ENDING));
    let parts = name
        .and_then(|name| name.rsplit_once('-'))
        .and_then(|(contract, major)| Some((contract, major.parse().ok()?)))
        .filter(|(_, major)| *major > 0);
    let (contract, major) = parts.ok_or_else(|| {
        Problem::new(
            path,
            "its name is not `<contract>-<major>.schema.json`, from 1 on",
        )
    })?;
    Ok(Schema {
        path: path.to_owned(),
        contract: contract.to_owned(),
        major,
        content: parse(path, &repository.read(path)?)?,
    })
}

fn parse(path: &str, content: &str) -> Result<Value, Problem> {
    serde_json::from_str(content).map_err(|error| Problem::new(path, error))
}
