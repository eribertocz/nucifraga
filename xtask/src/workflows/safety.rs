//! What a workflow may do (CIN-1.2), and that nothing is repeated until it passes (TST-2.2).

use super::yaml::Node;
use super::{Workflow, steps};
use crate::finding::Finding;

const RULE: &str = "CIN-1.2";

/// The only permission to write that a job has: opening the issue of a library that leaves us alone (TEC-4.5).
const MAY_WRITE: [(&str, &str, &str); 1] =
    [(".github/workflows/weekly.yml", "libraries", "issues")];

/// The events that a workflow may have. Others are caused by anybody, or give secrets to a change from outside.
const EVENTS: [&str; 3] = ["pull_request", "push", "schedule"];

/// Where a value of the host would be read as part of a program. It enters by `env`, which only gives a text.
const PROGRAMS: [&str; 2] = ["run", "script"];

const COMMIT_LENGTH: usize = 40;

pub(super) fn check(workflow: &Workflow<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    for event in workflow
        .content
        .get("on")
        .map(Node::names)
        .unwrap_or_default()
    {
        if !EVENTS.contains(&event) {
            let reason = format!("the event `{event}` is not one of {}", EVENTS.join(", "));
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
        findings.extend(images(workflow, name, job));
        findings.extend(several_commands(workflow, name, job));
        for step in steps(job) {
            findings.extend(action(workflow, name, step));
        }
        for (key, text) in job.texts() {
            if PROGRAMS.contains(&key) {
                findings.extend(command(workflow, name, text));
            }
        }
        for (_, text) in runs(job).filter(|(key, _)| !PROGRAMS.contains(key)) {
            findings.extend(command(workflow, name, text));
        }
    }
    findings.extend(shell(workflow));
    if workflow.is_of_changes() && names_secrets(&workflow.content) {
        let reason = "it uses a secret in changes that may come from outside";
        findings.push(workflow.finding(RULE, "", reason));
    }
    findings
}

/// The command of each step with its key, which may have capitals. Only here: in `env`, `RUN` is the name of a text.
fn runs(job: &Node) -> impl Iterator<Item = (&str, &str)> {
    let entries = steps(job).iter().flat_map(Node::entries);
    entries
        .filter(|(key, _)| key.eq_ignore_ascii_case("run"))
        .filter_map(|(key, value)| Some((key.as_str(), value.text()?)))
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

/// `${{ secrets.KEY }}` in any of its forms, and `secrets: inherit`.
fn names_secrets(content: &Node) -> bool {
    let texts = content.texts();
    texts.iter().any(|(key, text)| {
        *key == "secrets" || expressions(text).any(|one| one.contains("secrets"))
    }) || content.keys().contains(&"secrets")
}

fn expressions(text: &str) -> impl Iterator<Item = &str> {
    text.split("${{")
        .skip(1)
        .filter_map(|rest| rest.split("}}").next())
}

/// The image of a container is fixed by its hash, as an action.
fn images(workflow: &Workflow<'_>, name: &str, job: &Node) -> Vec<Finding> {
    let places = ["container", "services"]
        .iter()
        .filter_map(|key| job.get(key));
    let texts = places.flat_map(|place| match place {
        Node::Text(image) => vec![image.as_str()],
        other => other
            .texts()
            .into_iter()
            .filter(|(key, _)| *key == "image")
            .map(|(_, image)| image)
            .collect(),
    });
    let loose = texts.filter(|image| !image.contains("@sha256:"));
    loose
        .map(|image| {
            workflow.finding(
                RULE,
                name,
                format!("the image `{image}` is not fixed by its hash"),
            )
        })
        .collect()
}

/// The words with which a command would try again until it passes.
const LOOPS: [&str; 3] = ["for", "until", "while"];

fn command(workflow: &Workflow<'_>, job: &str, text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for expression in expressions(text) {
        let reason = format!("a command holds `{}`: pass it by `env`", expression.trim());
        findings.push(workflow.finding(RULE, job, reason));
    }
    let command = text.trim();
    let alone = command.starts_with("cargo xtask check") && command.lines().count() == 1;
    if command.contains("cargo xtask check") && !alone {
        let reason = "a step that runs `cargo xtask check` has only that line: its answer is that of the step";
        findings.push(workflow.finding("TST-2.2", job, reason));
    }
    for hides in ["set +e", "|"]
        .iter()
        .filter(|hides| text.contains(**hides))
    {
        findings.push(workflow.finding("TST-2.2", job, format!("`{hides}` hides a failure")));
    }
    if leaves_behind(text) {
        let reason = "`&` hides a failure: only ` && ` and ` 2>&1` are admitted";
        findings.push(workflow.finding("TST-2.2", job, reason));
    }
    let mut begins = text
        .split(['\n', ';', '&', '|', '{', '('])
        .filter_map(|part| part.split_whitespace().next());
    if let Some(word) = begins.find(|word| LOOPS.contains(word)) {
        findings.push(workflow.finding(
            "TST-2.2",
            job,
            format!("`{word}`: nothing is tried more than once"),
        ));
    }
    findings
}

/// Whether a command may go on without waiting for another. Any `&` counts, also between quotes, except in these two forms.
fn leaves_behind(text: &str) -> bool {
    let rest = text.replace(" && ", " ").replace(" 2>&1", " ");
    rest.contains('&')
}

/// On Linux that of the host ends on the first failure, and another one may not. Nobody needs to choose it.
fn shell(workflow: &Workflow<'_>) -> Option<Finding> {
    let reason = "`shell` may take away the end on the first failure: no step chooses it";
    let keys = workflow.content.keys();
    let chosen = keys.iter().any(|key| key.eq_ignore_ascii_case("shell"));
    chosen.then(|| workflow.finding("TST-2.2", "", reason))
}

/// The shell of Windows goes on after a program that fails, and the step ends as its last one. So a job that is not
/// always of Linux has one command in each step.
fn several_commands(workflow: &Workflow<'_>, name: &str, job: &Node) -> Vec<Finding> {
    let system = job.get("runs-on").and_then(Node::text);
    if system.is_some_and(|system| system.starts_with("ubuntu-") && !system.contains("${{")) {
        return Vec::new();
    }
    let several = runs(job).filter(|(_, text)| text.trim().contains(['\n', ';']));
    let reason = "a step has one command where the system is not a fixed Linux: another shell may go on after a failure";
    several
        .map(|_| workflow.finding("TST-2.2", name, reason))
        .collect()
}

/// Nothing goes on after a failure, and nothing is tried again.
fn repetition(workflow: &Workflow<'_>, name: &str, job: &Node) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (key, text) in job.texts() {
        let goes_on = key == "continue-on-error" && text != "false";
        let again = ["retry", "retries", "rerun"]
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
