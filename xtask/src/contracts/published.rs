//! What is already published is only added to (ENG-3.1): inside a major version, a schema admits all that it admitted
//! (CON-1.4).

mod compared;

use super::{FOLDER, parse};
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;
use crate::version::Version;
use compared::{Less, compare};

/// Compares the contracts with those of the last release. Before the first one there is nothing to compare.
pub(super) fn check(repository: &Repository) -> Result<Vec<Finding>, Problem> {
    let Some(release) = last_release(repository)? else {
        return Ok(Vec::new());
    };
    let mut findings = Vec::new();
    let list =
        process::read(&mut repository.git(["ls-tree", "-r", "--name-only", &release, FOLDER]))?;
    for path in list.lines() {
        let before = process::read(&mut repository.git(["show", &format!("{release}:{path}")]))?;
        if !repository.exists(path) {
            findings.push(Finding::new(
                "ENG-3.1",
                path,
                format!("{release} has it, and this change removes it"),
            ));
            continue;
        }
        let less = compare(
            &parse(path, &before)?,
            &parse(path, &repository.read(path)?)?,
        );
        findings.extend(less.into_iter().map(|less| match less {
            Less::Removed(place) => Finding::new(
                "ENG-3.1",
                path,
                format!("{release} has `{place}`, and this change removes it"),
            ),
            Less::Changed(place) => Finding::new(
                "CON-1.4",
                path,
                format!("`{place}` is not that of {release}, and may admit less: it goes in a new major version"),
            ),
        }));
    }
    Ok(findings)
}

/// The newest one that this branch comes from: a tag of another branch says nothing of what this one published.
fn last_release(repository: &Repository) -> Result<Option<String>, Problem> {
    let tags = process::read(&mut repository.git([
        "for-each-ref",
        "--merged=HEAD",
        "--format=%(refname:short)",
        "refs/tags",
    ]))?;
    let versions = tags
        .lines()
        .filter_map(|tag| Some((Version::of_tag(tag)?, tag)));
    Ok(versions.max().map(|(_, tag)| tag.to_owned()))
}

#[cfg(test)]
mod tests;
