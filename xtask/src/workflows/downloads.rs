//! What the machines of the CI download and run is in one list with its SHA-256, and one program brings it (TEC-3.7).
//!
//! A download has too many forms to look for each one, so it is the other way round: these commands and these actions are
//! known to bring nothing, and any other one is refused.

mod commands;
mod list;

use super::yaml::{self, Node};
use super::{FOLDER, Workflow, steps};
use crate::finding::Finding;
use crate::repository::Page;
use list::List;

const RULE: &str = "TEC-3.7";
const LIST: &str = "architecture/downloads.toml";
const TOOLCHAIN: &str = "rust-toolchain.toml";

/// The program that compares each download before opening it.
const PROGRAM: [&str; 2] = ["python3", "xtask/downloads.py"];
/// What it calls the compiler, without which `cargo` would bring one by itself.
const COMPILER: &str = "compiler";

/// The commands of the workflows that bring nothing, by their first words.
const KNOWN: [&[&str]; 18] = [
    &["["],
    &["case"],
    &["cat"],
    &["chmod"],
    &["cp"],
    &["echo"],
    &["exit"],
    &["gh", "issue"],
    &["git", "config"],
    &["mkdir"],
    &["own/travel"],
    &["plutil"],
    &["skopeo", "login"],
    // Ubuntu signs its packages and withdraws the old versions, so a value kept would break by itself.
    &["sudo", "apt-get", "update", "--quiet"],
    &[
        "sudo",
        "apt-get",
        "install",
        "--yes",
        "--quiet",
        "--no-install-recommends",
        "musl-tools",
    ],
    // These three need the compiler. Their libraries are fixed by `Cargo.lock`.
    &["cargo", "bench"],
    &["cargo", "clippy"],
    &["cargo", "xtask"],
];

/// Those that admit nothing after them.
const WHOLE: &str = "apt-get";

/// What begins the variables of rustup: with one, `cargo` would bring another compiler. Only [`PROGRAM`] sets them, inside.
const OF_RUSTUP: &str = "RUSTUP_";
const ANOTHER: &str = "may choose a compiler that is not compared";

/// The actions that bring nothing to run. Each one is fixed by its commit (CIN-1.2).
const ACTIONS: [&str; 5] = [
    "actions/attest-build-provenance",
    "actions/cache",
    "actions/checkout",
    "actions/download-artifact",
    "actions/upload-artifact",
];

/// The condition of a step that only the machines of Linux run.
const ONLY_LINUX: &str = "runner.os == 'Linux'";

pub(crate) fn check_downloads(pages: &[Page]) -> Vec<Finding> {
    let workflows: Vec<_> = pages
        .iter()
        .filter(|page| page.path.starts_with(FOLDER))
        .collect();
    if workflows.is_empty() {
        return Vec::new();
    }
    let content = |path: &str| {
        let page = pages.iter().find(|page| page.path == path);
        page.map_or("", |page| page.content.as_str())
    };
    let list = match List::read(content(LIST)) {
        Ok(list) => list,
        Err(reason) => return vec![Finding::new(RULE, LIST, reason)],
    };
    let mut reasons = list.lacks();
    reasons.extend(list.lacks_of_the_compiler(content(TOOLCHAIN)));
    let mut findings: Vec<_> = reasons
        .into_iter()
        .map(|reason| Finding::new(RULE, LIST, reason))
        .collect();
    for page in workflows {
        // One that cannot be read is told by the other checks of the workflows.
        let Ok(content) = yaml::read(&page.content) else {
            continue;
        };
        let workflow = Workflow {
            path: &page.path,
            content,
        };
        let reasons = chosen(&workflow.content).into_iter();
        findings.extend(reasons.map(|reason| workflow.finding(RULE, "", reason)));
        for (name, job) in workflow.jobs() {
            let reasons = Job::new(job, &list).check().into_iter();
            findings.extend(reasons.map(|reason| workflow.finding(RULE, name, reason)));
        }
    }
    findings
}

/// A job, read from its first step to its last one.
struct Job<'a> {
    node: &'a Node,
    list: &'a List,
    machines: Vec<&'a str>,
    /// Whether a step before brought the compiler in every machine.
    has_compiler: bool,
    reasons: Vec<String>,
}

impl<'a> Job<'a> {
    fn new(node: &'a Node, list: &'a List) -> Self {
        Self {
            node,
            list,
            machines: machines(node),
            has_compiler: false,
            reasons: Vec::new(),
        }
    }

    fn check(mut self) -> Vec<String> {
        for key in ["container", "services", "uses"] {
            if self.node.get(key).is_some() {
                let reason = format!("`{key}` brings what is not in `{LIST}`");
                self.reasons.push(reason);
            }
        }
        self.reasons.extend(chosen(self.node));
        for step in steps(self.node) {
            self.reasons.extend(chosen(step));
            let action = step.get("uses").and_then(Node::text).unwrap_or_default();
            let name = action.split('@').next().unwrap_or_default();
            if !name.is_empty() && !ACTIONS.contains(&name) {
                let reason = format!("the action `{name}` may bring what is not in `{LIST}`");
                self.reasons.push(reason);
            }
            let Some(run) = step.get("run").and_then(Node::text) else {
                continue;
            };
            if run.contains(OF_RUSTUP) {
                self.reasons
                    .push(format!("`{OF_RUSTUP}…` in a command {ANOTHER}"));
            }
            match commands::read(run) {
                Ok(commands) => {
                    let condition = step.get("if").and_then(Node::text);
                    for command in commands {
                        self.command(&command, condition);
                    }
                }
                Err(reason) => self.reasons.push(reason),
            }
        }
        self.reasons
    }

    fn command(&mut self, command: &[String], condition: Option<&str>) {
        let words: Vec<&str> = command.iter().map(String::as_str).collect();
        if let Some(asked) = words.strip_prefix(&PROGRAM) {
            return self.brings(asked, condition);
        }
        let known = KNOWN.iter().any(|known| {
            words.starts_with(known) && (!known.contains(&WHOLE) || known.len() == words.len())
        });
        let line = words.join(" ");
        if !known {
            self.reasons.push(format!(
                "`{line}` may bring what is not in `{LIST}`: only `{}` brings, and it compares before opening",
                PROGRAM.join(" ")
            ));
        } else if words.first() == Some(&"cargo") {
            self.needs_compiler(&line);
        }
    }

    fn brings(&mut self, asked: &[&str], condition: Option<&str>) {
        let line = [&PROGRAM[..], asked].concat().join(" ");
        if asked.is_empty() {
            self.reasons.push(format!("`{line}` does not say what"));
        }
        for what in asked {
            if *what == COMPILER {
                self.has_compiler = condition.is_none();
            } else if *what == "cargo-deny" {
                self.needs_compiler(&line);
            }
            let machines = self.machines.iter().filter(|machine| {
                // The others do not run the step.
                condition != Some(ONLY_LINUX) || machine.starts_with("ubuntu-")
            });
            let lacks = machines.filter_map(|machine| self.list.lacks_for(what, machine));
            self.reasons.extend(lacks);
        }
    }

    fn needs_compiler(&mut self, line: &str) {
        if !self.has_compiler {
            self.reasons.push(format!(
                "`{line}` runs the compiler before it is compared: `{} {COMPILER}` goes first, without a condition",
                PROGRAM.join(" ")
            ));
        }
    }
}

/// The variables of rustup in the `env` of a workflow, a job or a step. Windows does not tell capitals apart.
fn chosen(node: &Node) -> Vec<String> {
    let variables = node.get("env").map_or(&[][..], Node::entries).iter();
    variables
        .filter(|(name, _)| name.to_uppercase().starts_with(OF_RUSTUP))
        .map(|(name, _)| format!("`{name}` in `env` {ANOTHER}"))
        .collect()
}

/// The machines of a job: one, or those of its matrix.
fn machines(job: &Node) -> Vec<&str> {
    let one = job.get("runs-on").map(Node::names).unwrap_or_default();
    let key = one
        .first()
        .and_then(|text| text.strip_prefix("${{ matrix."))
        .and_then(|text| text.strip_suffix(" }}"));
    let (Some(key), Some(matrix)) = (key, job.get("strategy").and_then(|one| one.get("matrix")))
    else {
        return one;
    };
    let included = matrix.get("include").map_or(&[][..], Node::items);
    let included = included.iter().filter_map(|one| one.get(key)?.text());
    let mut machines = matrix.get(key).map(Node::names).unwrap_or_default();
    machines.extend(included);
    machines
}

#[cfg(test)]
mod tests;
