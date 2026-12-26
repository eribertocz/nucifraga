//! What has to be true before a version is published (CIN-2.1, CIN-2.2, CIN-2.4). One that is not stops it all.

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::Release;
use super::registry::{Run, check_unused};
use super::sheet::WORKFLOW;
use crate::checks::Context;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::version::check_tag;

const RULE: &str = "CIN-2.1";
const CHANGES: &str = "CHANGELOG.md";
const SECURITY: &str = "SECURITY.md";
const MAIN: &str = "origin/main";

/// How the host says that a run or a check passed.
const PASSED: &str = "success";

#[derive(Deserialize)]
struct Checks {
    check_runs: Vec<Ended>,
}

#[derive(Deserialize)]
struct Runs {
    workflow_runs: Vec<Ended>,
}

#[derive(Deserialize)]
struct Ended {
    conclusion: Option<String>,
}

#[derive(Deserialize)]
struct Page {
    tag_name: String,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
}

/// What is missing to publish this tag. It fails if the host does not answer: that is never taken as good.
pub(super) fn check_conditions(
    context: &Context,
    release: &Release,
    tag: &str,
    run: Run<'_>,
) -> Result<Vec<Finding>, Problem> {
    let mut findings: Vec<Finding> = check_tag(tag).into_iter().collect();
    let Release {
        version, commit, ..
    } = release;
    if tag != format!("v{version}") {
        let reason = format!("the program is {version}: its tag is `v{version}`");
        findings.push(Finding::new(RULE, tag, reason));
    }
    let mut is_ancestor =
        context
            .repository
            .git(["merge-base", "--is-ancestor", commit.as_str(), MAIN]);
    if !process::run(&mut is_ancestor)?.success {
        findings.push(Finding::new(RULE, commit, "it is not of the main branch"));
    }
    findings.extend(of_the_host(context, commit, tag)?);
    findings.extend(check_unused(&release.image(), run)?);
    if notes(&context.repository.read(CHANGES)?, version).is_none() {
        let reason = format!("it has no `## {version}` with what changes");
        findings.push(Finding::new(RULE, CHANGES, reason));
    }
    findings.extend(supported(&context.repository.read(SECURITY)?, version));
    Ok(findings)
}

/// What the host knows: that everything passed in this commit, and that nobody sent this version.
fn of_the_host(context: &Context, commit: &str, tag: &str) -> Result<Vec<Finding>, Problem> {
    let mut findings = Vec::new();
    let passed = |ended: &[Ended]| {
        let last = ended.first().and_then(|one| one.conclusion.as_deref());
        last == Some(PASSED)
    };
    let checks: Checks = ask(
        context,
        &format!("commits/{commit}/check-runs?check_name=ci&filter=latest"),
    )?;
    if !passed(&checks.check_runs) {
        findings.push(Finding::new(RULE, commit, "its check `ci` did not pass"));
    }
    let workflow = WORKFLOW.rsplit('/').next().unwrap_or_default();
    let rehearsals: Runs = ask(
        context,
        &format!("actions/workflows/{workflow}/runs?head_sha={commit}&branch=main&event=push"),
    )?;
    if !passed(&rehearsals.workflow_runs) {
        let reason = "the release was not rehearsed whole on it, or the rehearsal did not pass";
        findings.push(Finding::new(RULE, commit, reason));
    }
    findings.extend(check_page(context, tag)?);
    Ok(findings)
}

/// The release that the maintainer creates with the tag is a pre-release, and nobody sent anything to it.
pub(super) fn check_page(context: &Context, tag: &str) -> Result<Vec<Finding>, Problem> {
    let pages: Vec<Page> = ask(context, "releases?per_page=100")?;
    let Some(page) = pages.iter().find(|page| page.tag_name == tag) else {
        let reason = "it has no release: it is created with the tag, in the page of the host";
        return Ok(vec![Finding::new(RULE, tag, reason)]);
    };
    let mut findings = Vec::new();
    if !page.prerelease {
        let reason = "its release is not marked as a pre-release, and it has no files yet";
        findings.push(Finding::new(RULE, tag, reason));
    }
    if !page.assets.is_empty() {
        let names: Vec<&str> = page
            .assets
            .iter()
            .map(|asset| asset.name.as_str())
            .collect();
        let reason = format!(
            "it has files already, and nothing published changes: it needs another version. There are: {}",
            names.join(", ")
        );
        findings.push(Finding::new("CIN-2.2", tag, reason));
    }
    Ok(findings)
}

fn ask<T: DeserializeOwned>(context: &Context, address: &str) -> Result<T, Problem> {
    let address = format!("repos/{}/{address}", context.slug()?);
    let answer = (context.ask)(&address)?;
    serde_json::from_str(&answer).map_err(|error| Problem::new(address, error))
}

/// What the list of changes says of a version. Nothing, if it says nothing.
fn notes<'a>(changes: &'a str, version: &str) -> Option<&'a str> {
    let title = format!("\n## {version}\n");
    let (_, after) = changes.split_once(&title)?;
    let section = after.split("\n## ").next().unwrap_or_default().trim();
    (!section.is_empty()).then_some(section)
}

/// Whoever finds a vulnerability reads there whether their version is corrected (CIN-2.4, DEL-3.3).
fn supported(page: &str, version: &str) -> Option<Finding> {
    let minor = version.rsplit_once('.').map_or(version, |(minor, _)| minor);
    let paragraph = page
        .split("\n\n")
        .find(|one| one.contains("**Supported versions.**"));
    let says = paragraph.is_some_and(|text| {
        text.split(|one: char| !(one.is_ascii_digit() || one == '.'))
            .any(|word| word.trim_end_matches('.') == minor)
    });
    let reason = format!("its supported versions do not name {minor}");
    (!says).then(|| Finding::new("CIN-2.4", SECURITY, reason))
}

#[cfg(test)]
mod tests;
