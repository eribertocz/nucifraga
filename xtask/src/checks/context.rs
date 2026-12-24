//! What the checks know of where they run. It is read once, when the program begins.

use std::path::PathBuf;

use serde::Deserialize;

use crate::change::{Branch, Change, Issue};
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
    /// Reads an address of the interface of the host.
    pub(crate) ask: fn(&str) -> Result<String, Problem>,
}

/// The main branch as the host has it.
const MAIN: &str = "origin/main";

#[derive(Deserialize)]
struct Text {
    body: Option<String>,
    /// The host answers a change where an issue is asked for, and this says so.
    pull_request: Option<serde_json::Value>,
}

impl Text {
    fn body(self) -> String {
        self.body.unwrap_or_default().replace("\r\n", "\n")
    }
}

impl Context {
    /// What this branch adds to the main one.
    pub(crate) fn change(&self) -> Result<Change, Problem> {
        let branch = match &self.branch {
            Some(name) => Branch::of_change(name),
            None => {
                let name = process::read(&mut self.repository.git(["branch", "--show-current"]))?;
                Branch::of_here(name.trim())
            }
        };
        Change::read(&self.repository, branch, MAIN)
    }

    /// The issue, or nothing if this computer cannot ask the host. In the CI it has to answer.
    pub(super) fn issue(&self, number: u64) -> Result<Option<Issue>, Problem> {
        let address = format!("issues/{number}");
        let Some(text) = self.text(&address)? else {
            return Ok(None);
        };
        if text.pull_request.is_some() {
            return Err(Problem::new(
                address,
                "it is a change, and a change is not its own issue",
            ));
        }
        Ok(Some(Issue::new(number, text.body())))
    }

    /// The description of the change, or nothing if it is not open yet.
    pub(super) fn description(&self) -> Result<Option<String>, Problem> {
        let Some(number) = self.number else {
            return Ok(None);
        };
        Ok(self.text(&format!("pulls/{number}"))?.map(Text::body))
    }

    fn text(&self, address: &str) -> Result<Option<Text>, Problem> {
        let answer = match (self.ask)(&format!("repos/{}/{address}", self.slug()?)) {
            Err(_) if self.place == Place::Here => return Ok(None),
            answer => answer?,
        };
        serde_json::from_str(&answer)
            .map(Some)
            .map_err(|error| Problem::new(address, error))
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
