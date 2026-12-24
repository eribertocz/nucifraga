//! A change against the rules of the repository: its branch, its commits, its files, its reviews and its tests.

mod branch;
mod commits;
mod files;
mod issue;
mod proof;
mod reviews;

pub(crate) use branch::{Branch, check_branch};
pub(crate) use commits::{Commit, check_commits, reasons_for_slower};
pub(crate) use files::{check_files, check_sides, only_text, specification, within};
pub(crate) use issue::Issue;
pub(crate) use proof::check_proof;
pub(crate) use reviews::check_reviews;

use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

/// What a branch adds to the main one.
pub(crate) struct Change {
    pub(crate) branch: Branch,
    /// Where it left the main branch.
    pub(crate) base: String,
    pub(crate) commits: Vec<Commit>,
    /// Every file that it adds, changes or deletes, also what is not yet in a commit.
    pub(crate) files: Vec<String>,
}

impl Change {
    /// It fails if git does not know the main branch.
    pub(crate) fn read(
        repository: &Repository,
        branch: Branch,
        main: &str,
    ) -> Result<Self, Problem> {
        let base = process::read(&mut repository.git(["merge-base", main, "HEAD"]))?
            .trim()
            .to_owned();
        let mut files: Vec<String> = Vec::new();
        for list in [
            repository.git(["diff", "--name-only", "--no-renames", "-z", &base]),
            repository.git(["ls-files", "--others", "--exclude-standard", "-z"]),
        ] {
            let mut list = list;
            files.extend(
                process::read(&mut list)?
                    .split_terminator('\0')
                    .map(str::to_owned),
            );
        }
        files.sort();
        files.dedup();
        Ok(Self {
            branch,
            commits: commits::read(repository, &base)?,
            base,
            files,
        })
    }
}

#[cfg(test)]
mod tests;
