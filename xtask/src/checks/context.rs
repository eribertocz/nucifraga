//! What the checks know of where they run. It is read once, when the program begins.

use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;

use crate::change::{Change, Issue};
use crate::dependencies::Day;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

/// Who runs the checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Place {
    Ci,
    Here,
}

pub(crate) struct Context {
    pub(crate) repository: Repository,
    pub(crate) place: Place,
    pub(crate) today: Day,
    /// The folder where Cargo keeps what it downloads.
    pub(crate) cargo_home: PathBuf,
    /// The branch of the change, when the CI looks at one and git is in no branch.
    pub(crate) branch: Option<String>,
    /// The number of the change in the host, once it is open.
    pub(crate) number: Option<u64>,
    /// The program that asks the host.
    pub(crate) client: PathBuf,
}

/// The main branch as the host has it.
const MAIN: &str = "origin/main";

#[derive(Deserialize)]
struct Text {
    body: Option<String>,
}

impl Context {
    /// What this branch adds to the main one.
    pub(crate) fn change(&self) -> Result<Change, Problem> {
        let branch = match &self.branch {
            Some(branch) => branch.clone(),
            None => process::read(&mut self.repository.git(["branch", "--show-current"]))?,
        };
        Change::read(&self.repository, branch.trim(), MAIN)
    }

    /// The issue, or nothing if this computer cannot ask the host. In the CI it has to answer.
    pub(super) fn issue(&self, number: u64) -> Result<Option<Issue>, Problem> {
        let body = self.body(&format!("issues/{number}"))?;
        Ok(body.map(|body| Issue::new(number, body)))
    }

    /// The description of the change, or nothing if it is not open yet.
    pub(super) fn description(&self) -> Result<Option<String>, Problem> {
        self.number
            .map_or(Ok(None), |number| self.body(&format!("pulls/{number}")))
    }

    fn body(&self, address: &str) -> Result<Option<String>, Problem> {
        let answer = match self.ask(&format!("repos/{}/{address}", self.slug()?)) {
            Err(_) if self.place == Place::Here => return Ok(None),
            answer => answer?,
        };
        let text: Text =
            serde_json::from_str(&answer).map_err(|error| Problem::new(address, error))?;
        Ok(Some(text.body.unwrap_or_default().replace("\r\n", "\n")))
    }

    /// Reads an address of the interface of the host.
    pub(super) fn ask(&self, address: &str) -> Result<String, Problem> {
        process::read(Command::new(&self.client).args(["api", address]))
    }

    /// The owner and the name of the repository in the host.
    pub(super) fn slug(&self) -> Result<String, Problem> {
        let manifest: toml::Table = self.repository.read_toml("Cargo.toml")?;
        let address = manifest
            .get("workspace")
            .and_then(|one| one.get("package")?.get("repository")?.as_str());
        let slug = address.and_then(|address| address.strip_prefix("https://github.com/"));
        slug.map(str::to_owned)
            .ok_or_else(|| Problem::new("Cargo.toml", "it does not say its repository"))
    }
}
