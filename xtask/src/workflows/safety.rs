//! What a workflow may do (CIN-1.2), and that nothing is repeated until it passes (TST-2.2).

use super::yaml::Node;
use super::{Workflow, steps};
use crate::finding::Finding;

const RULE: &str = "CIN-1.2";

const RELEASE: &str = ".github/workflows/release.yml";

/// The only permissions to write: opening the issue of a library that leaves us alone (TEC-4.5), signing a version with the
/// identity of its workflow (CIN-1.3), and publishing it with its image (CIN-2).
const MAY_WRITE: [(&str, &str, &str); 5] = [
    (".github/workflows/weekly.yml", "libraries", "issues"),
    (RELEASE, "sign", "id-token"),
    (RELEASE, "sign", "attestations"),
    (RELEASE, "publish", "contents"),
    (RELEASE, "publish", "packages"),
];

/// The whole condition of a job of the release that writes: a rehearsal neither signs nor publishes (CIN-2.1).
const ONLY_FOR_A_TAG: &str = "github.ref_type == 'tag'";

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
        findings.extend(only_for_a_tag(workflow, name, job));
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
        findings.extend(capitals(workflow, name, job));
    }
    findings.extend(shell(workflow));
    if workflow.is_of_changes() && names_secrets(&workflow.content) {
        let reason = "it uses a secret in changes that may come from outside";
        findings.push(workflow.finding(RULE, "", reason));
    }
    findings
}

/// The other checks look for each key as it is written here, so one with a capital would pass without being looked at.
fn capitals(workflow: &Workflow<'_>, name: &str, job: &Node) -> Vec<Finding> {
    let entries = std::iter::once(job)
        .chain(steps(job))
        .flat_map(Node::entries);
    entries
        .filter(|(key, _)| key.contains(char::is_uppercase))
        .map(|(key, _)| workflow.finding("TST-2.2", name, format!("the key `{key}` has a capital")))
        .collect()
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

fn only_for_a_tag(workflow: &Workflow<'_>, name: &str, job: &Node) -> Option<Finding> {
    let permissions = job.get("permissions").map_or(&[][..], Node::entries);
    let writes = permissions
        .iter()
        .any(|(_, level)| level.text() == Some("write"));
    let condition = job.get("if").and_then(Node::text);
    let reason = format!("it writes, so it runs only `if: {ONLY_FOR_A_TAG}`");
    (workflow.path == RELEASE && writes && condition != Some(ONLY_FOR_A_TAG))
        .then(|| workflow.finding("CIN-2.1", name, reason))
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
pub(super) fn names_secrets(content: &Node) -> bool {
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
    if text.replace(" 2>&1", " ").contains('&') {
        let reason = "`&` may hide a failure: only ` 2>&1` is admitted";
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
    let commands = steps(job).iter().filter_map(|step| step.get("run")?.text());
    let several = commands.filter(|text| text.trim().contains(['\n', ';']));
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
