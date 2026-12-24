//! The runners are shared by the platform (FLU-1.7).

use super::yaml::Node;
use super::{Workflow, steps};
use crate::finding::Finding;

const RULE: &str = "FLU-1.7";
/// No job takes longer than this, not even at night.
const LONGEST: u32 = 90;
/// What begins only after Linux passes.
const AFTER_LINUX: [&str; 2] = ["macos", "windows"];
/// The job of Linux on which the others wait.
const LINUX: &str = "linux";

pub(super) fn check(workflow: &Workflow<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    if workflow.is_of_changes() {
        findings.extend(cancels(workflow));
    }
    for (name, job) in workflow.jobs() {
        let minutes = job.get("timeout-minutes").and_then(Node::text);
        if !minutes
            .and_then(|text| text.parse().ok())
            .is_some_and(|limit: u32| limit <= LONGEST)
        {
            let reason =
                format!("it has no limit of time, `timeout-minutes`, of {LONGEST} at most");
            findings.push(workflow.finding(RULE, name, reason));
        }
        let texts = job.texts();
        let expensive = texts.iter().any(|(_, text)| {
            AFTER_LINUX
                .iter()
                .any(|system| text.to_lowercase().starts_with(system))
        });
        if expensive && !job.get("needs").is_some_and(|needs| needs.has(LINUX)) {
            let reason = format!("macOS and Windows begin after Linux passes: `needs: {LINUX}`");
            findings.push(workflow.finding(RULE, name, reason));
        }
        findings.extend(caches(workflow, name, job));
    }
    findings
}

/// A new push cancels the earlier run, and closing the change cancels the last one.
fn cancels(workflow: &Workflow<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let concurrency = workflow.content.get("concurrency");
    let cancels = concurrency
        .and_then(|one| one.get("cancel-in-progress"))
        .and_then(Node::text);
    // In the main branch nothing is cancelled: each commit has its own answer.
    let group = concurrency
        .and_then(|one| one.get("group"))
        .and_then(Node::text)
        .unwrap_or_default();
    if cancels.is_none_or(|text| text == "false")
        || !group.contains("github.event.pull_request.number")
    {
        findings.push(workflow.finding(
            RULE,
            "",
            "a new push does not cancel the earlier run of its change",
        ));
    }
    let event = workflow
        .content
        .get("on")
        .and_then(|on| on.get("pull_request"));
    if !event
        .and_then(|event| event.get("types"))
        .is_some_and(|types| types.has("closed"))
    {
        findings.push(workflow.finding(
            RULE,
            "",
            "a change that is closed does not cancel its run: the type `closed`",
        ));
    }
    findings
}

/// The key of a cache follows the lock files.
fn caches(workflow: &Workflow<'_>, name: &str, job: &Node) -> Vec<Finding> {
    let mut findings = Vec::new();
    for step in steps(job) {
        let uses = step.get("uses").and_then(Node::text).unwrap_or_default();
        let key = step
            .get("with")
            .and_then(|with| with.get("key"))
            .and_then(Node::text);
        if uses.starts_with("actions/cache")
            && !key.is_some_and(|key| key.contains("hashFiles('Cargo.lock'"))
        {
            findings.push(workflow.finding(
                RULE,
                name,
                "the key of its cache does not follow `Cargo.lock`",
            ));
        }
    }
    findings
}
