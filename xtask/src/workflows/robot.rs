//! The robot that proposes the updates each week (TEC-4.4). It only proposes: it has no way to merge.

use super::yaml::{self, Node};
use crate::finding::Finding;
use crate::repository::Page;

const RULE: &str = "TEC-4.4";
const PATH: &str = ".github/dependabot.yml";
/// What the repository takes from others: its libraries and the actions of its CI.
const ECOSYSTEMS: [&str; 2] = ["cargo", "github-actions"];
const DAYS_OF_WAIT: u32 = 7;
/// The words of a workflow that would merge what the robot proposes.
const MERGES: [&str; 3] = ["pr merge", "auto-merge", "automerge"];

pub(crate) fn check_robot(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let Some(page) = pages.iter().find(|page| page.path == PATH) else {
        return vec![Finding::new(
            RULE,
            PATH,
            "it does not exist: no robot proposes the updates",
        )];
    };
    match yaml::read(&page.content) {
        Ok(content) => findings.extend(check_updates(&content)),
        Err(reason) => findings.push(Finding::new(RULE, PATH, reason)),
    }
    for page in pages
        .iter()
        .filter(|page| page.path.starts_with(super::FOLDER))
    {
        for (number, line) in page.lines() {
            if MERGES.iter().any(|word| line.contains(word)) {
                let place = format!("{}:{number}", page.path);
                findings.push(Finding::new(
                    RULE,
                    place,
                    "a workflow does not merge: only the maintainer does",
                ));
            }
        }
    }
    findings
}

fn check_updates(content: &Node) -> Vec<Finding> {
    let mut findings = Vec::new();
    let updates = content.get("updates").map_or(&[][..], Node::items);
    for name in ECOSYSTEMS {
        let is_of =
            |update: &&Node| update.get("package-ecosystem").and_then(Node::text) == Some(name);
        let Some(update) = updates.iter().find(is_of) else {
            findings.push(Finding::new(
                RULE,
                PATH,
                format!("it does not look at `{name}`"),
            ));
            continue;
        };
        let interval = update
            .get("schedule")
            .and_then(|one| one.get("interval"))
            .and_then(Node::text);
        if interval != Some("weekly") {
            findings.push(Finding::new(
                RULE,
                PATH,
                format!("`{name}` is not looked at each week"),
            ));
        }
        let wait = update
            .get("cooldown")
            .and_then(|one| one.get("default-days"))
            .and_then(Node::text);
        if !wait
            .and_then(|days| days.parse().ok())
            .is_some_and(|days: u32| days >= DAYS_OF_WAIT)
        {
            let reason = format!("`{name}` proposes versions of less than {DAYS_OF_WAIT} days");
            findings.push(Finding::new("TEC-4.2", PATH, reason));
        }
    }
    findings
}
