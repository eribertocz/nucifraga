//! Every rule of an issue has a test with its identifier in the name.

use std::collections::BTreeSet;

use super::Issue;
use crate::finding::Finding;
use crate::source::Source;

/// What the plan writes for a rule that no machine proves: a person or a session looks at it.
const BY_SOMEBODY: [&str; 3] = ["Review", "A session ", "A person "];

pub(crate) fn check_proof(issue: &Issue, plan: &str, sources: &[Source]) -> Vec<Finding> {
    let tests: BTreeSet<&str> = sources
        .iter()
        .flat_map(Source::functions)
        .filter(|function| function.proves)
        .map(|function| function.name)
        .collect();
    let mut findings = Vec::new();
    let rules = issue.rules();
    if rules.is_empty() {
        findings.push(Finding::new(
            "CIN-1.4",
            format!("#{}", issue.number),
            "it names no rule",
        ));
    }
    for rule in rules {
        let name = rule.to_lowercase().replace(['-', '.'], "_");
        let named = |test: &&str| {
            test.strip_prefix(name.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
        };
        if !tests.iter().any(named) && !is_by_somebody(plan, &rule) {
            findings.push(Finding::new(
                "CIN-1.1",
                rule,
                format!("no test has `{name}` in its name"),
            ));
        }
    }
    findings
}

/// Whether the row of a rule in the plan says so.
fn is_by_somebody(plan: &str, rule: &str) -> bool {
    let begins = format!("| {rule} | ");
    let row = plan.lines().find_map(|line| line.strip_prefix(&begins));
    row.is_some_and(|row| {
        BY_SOMEBODY.iter().any(|start| row.starts_with(start)) || row.contains(" by the review")
    })
}
