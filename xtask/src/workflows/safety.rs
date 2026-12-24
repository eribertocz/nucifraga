//! What a workflow may do (CIN-1.2), and that nothing is repeated until it passes (TST-2.2).

use super::yaml::Node;
use super::{Workflow, steps};
use crate::finding::Finding;

const RULE: &str = "CIN-1.2";

/// The only permission to write that a job has: opening the issue of a library that leaves us alone (TEC-4.5).
const MAY_WRITE: [(&str, &str, &str); 1] =
    [(".github/workflows/weekly.yml", "libraries", "issues")];

/// The events that give the secrets of the repository to a change that comes from outside.
const DANGEROUS_EVENTS: [&str; 2] = ["pull_request_target", "workflow_run"];

/// What whoever sends a change writes. In a command it could be another command.
const WRITTEN_BY_OTHERS: [&str; 4] = [
    "github.event.",
    "github.head_ref",
    "github.ref_name",
    "inputs.",
];

const COMMIT_LENGTH: usize = 40;

pub(super) fn check(workflow: &Workflow<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let on = workflow.content.get("on");
    for event in DANGEROUS_EVENTS {
        if on.is_some_and(|on| on.has(event)) {
            let reason = format!("`{event}` gives secrets to a change that comes from outside");
            findings.push(workflow.finding(RULE, "", reason));
        }
    }
    findings.extend(permissions(
        workflow,
        "",
        workflow.content.get("permissions"),
    ));
    if workflow.content.get("permissions").is_none() {
        findings.push(workflow.finding(
            RULE,
            "",
            "it does not say its permissions: `permissions: {}`",
        ));
    }
    for (name, job) in workflow.jobs() {
        findings.extend(permissions(workflow, name, job.get("permissions")));
        findings.extend(repetition(workflow, name, job));
        findings.extend(action(workflow, name, job));
        for step in steps(job) {
            findings.extend(action(workflow, name, step));
            findings.extend(command(workflow, name, step));
        }
    }
    if workflow.is_of_changes()
        && workflow
            .content
            .texts()
            .iter()
            .any(|(_, text)| text.contains("secrets."))
    {
        findings.push(workflow.finding(
            RULE,
            "",
            "it uses a secret in changes that may come from outside",
        ));
    }
    findings
}

fn permissions(workflow: &Workflow<'_>, job: &str, asked: Option<&Node>) -> Vec<Finding> {
    let mut findings = Vec::new();
    let Some(asked) = asked else { return findings };
    if let Some(all) = asked.text() {
        findings.push(workflow.finding(
            RULE,
            job,
            format!("`permissions: {all}` is wider than what is needed"),
        ));
    }
    for (name, level) in asked.entries() {
        let accepted = MAY_WRITE.contains(&(workflow.path, job, name.as_str()));
        if !matches!(level.text(), Some("read" | "none")) && !accepted {
            findings.push(workflow.finding(
                RULE,
                job,
                format!("the permission to write `{name}` is wider than what is needed"),
            ));
        }
    }
    findings
}

/// An action is fixed by the hash of its commit, and the one that brings the code leaves no key behind.
fn action(workflow: &Workflow<'_>, job: &str, step: &Node) -> Vec<Finding> {
    let mut findings = Vec::new();
    let Some(uses) = step.get("uses").and_then(Node::text) else {
        return findings;
    };
    let commit = uses.split_once('@').map(|(_, version)| version);
    let fixed = commit.is_some_and(|commit| {
        commit.len() == COMMIT_LENGTH && commit.chars().all(|one| one.is_ascii_hexdigit())
    });
    if !fixed {
        findings.push(workflow.finding(
            RULE,
            job,
            format!("the action `{uses}` is not fixed by its hash"),
        ));
    }
    let keeps = step
        .get("with")
        .and_then(|with| with.get("persist-credentials"))
        .and_then(Node::text);
    if uses.starts_with("actions/checkout@") && keeps != Some("false") {
        findings.push(workflow.finding(
            RULE,
            job,
            "`actions/checkout` leaves its key: `persist-credentials: false`",
        ));
    }
    findings
}

fn command(workflow: &Workflow<'_>, job: &str, step: &Node) -> Vec<Finding> {
    let run = step.get("run").and_then(Node::text).unwrap_or_default();
    let mut findings = Vec::new();
    for expression in run
        .split("${{")
        .skip(1)
        .filter_map(|rest| rest.split("}}").next())
    {
        if WRITTEN_BY_OTHERS
            .iter()
            .any(|name| expression.contains(name))
        {
            let reason = format!(
                "a command holds `{}`, which others write: pass it by `env`",
                expression.trim()
            );
            findings.push(workflow.finding(RULE, job, reason));
        }
    }
    findings
}

/// Nothing goes on after a failure, and nothing is tried again.
fn repetition(workflow: &Workflow<'_>, name: &str, job: &Node) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (key, text) in job.texts() {
        let goes_on = key == "continue-on-error" && text != "false";
        let again = ["retry", "retries", "rerun", "|| true"]
            .iter()
            .find(|word| text.contains(**word));
        if goes_on {
            findings.push(workflow.finding("TST-2.2", name, "`continue-on-error` hides a failure"));
        } else if let Some(word) = again {
            findings.push(workflow.finding(
                "TST-2.2",
                name,
                format!("`{word}`: what fails is corrected, never repeated or hidden"),
            ));
        }
    }
    findings
}
