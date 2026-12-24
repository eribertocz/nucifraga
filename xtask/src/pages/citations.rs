//! No page cites a rule that does not exist (CIN-1.4).

use std::collections::BTreeSet;

use crate::finding::Finding;
use crate::repository::Page;

/// What reads the contracts of the other modules cites their rules too, and these families are of several modules.
const READ_OTHERS: [&str; 2] = ["models/", "tools/"];
const OF_SEVERAL: [&str; 4] = ["ADM", "CON", "PRI", "REQ"];

/// The rules, chapters and principles that the specification defines.
pub(crate) fn defined_rules(pages: &[Page]) -> BTreeSet<String> {
    let mut rules = BTreeSet::new();
    for page in pages.iter().filter(|page| page.path.starts_with("spec/")) {
        for line in page.content.lines() {
            let start = line.strip_prefix("| ").unwrap_or(line);
            let start = start.strip_prefix("- ").unwrap_or(start);
            let named = start
                .strip_prefix("**")
                .or_else(|| line.strip_prefix("## "));
            rules.extend(named.and_then(first_rule));
        }
    }
    rules
}

/// The specification checks its own pages with `tools/check.py`, which knows the rules of the other modules.
pub(crate) fn check_citations(pages: &[Page], rules: &BTreeSet<String>) -> Vec<Finding> {
    let families: BTreeSet<&str> = rules.iter().filter_map(|rule| family(rule)).collect();
    let mut findings = Vec::new();
    for page in pages.iter().filter(|page| !page.path.starts_with("spec/")) {
        let reads_others = READ_OTHERS.iter().any(|place| page.path.starts_with(place));
        let ours = |family: &str| {
            families.contains(family) && !(reads_others && OF_SEVERAL.contains(&family))
        };
        for (number, line) in page.lines() {
            for rule in cited(line) {
                if family(&rule).is_some_and(ours) && !rules.contains(&rule) {
                    findings.push(Finding::new(
                        "CIN-1.4",
                        format!("{}:{number}", page.path),
                        format!("it cites {rule}, which does not exist"),
                    ));
                }
            }
        }
    }
    findings
}

fn family(rule: &str) -> Option<&str> {
    rule.split('-').next()
}

/// The identifiers of a line with the form of a rule: three capitals, a hyphen and one or two numbers.
pub(crate) fn cited(line: &str) -> Vec<String> {
    line.split(|character: char| !(character.is_alphanumeric() || "-._".contains(character)))
        .filter_map(first_rule)
        .collect()
}

/// The rule with which a text begins. What follows it is not part of a longer name.
fn first_rule(text: &str) -> Option<String> {
    let (family, rest) = text.split_once('-')?;
    if family.len() != 3 || !family.chars().all(|one| one.is_ascii_uppercase()) {
        return None;
    }
    let (chapter, rest) = digits(rest)?;
    let (rule, rest) = match rest.strip_prefix('.').and_then(digits) {
        Some((number, rest)) => (format!("{family}-{chapter}.{number}"), rest),
        None => (format!("{family}-{chapter}"), rest),
    };
    let ends = !rest.starts_with(|next: char| next.is_alphanumeric() || next == '-');
    ends.then_some(rule)
}

fn digits(text: &str) -> Option<(&str, &str)> {
    let end = text
        .find(|one: char| !one.is_ascii_digit())
        .unwrap_or(text.len());
    text.split_at_checked(end)
        .filter(|(number, _)| !number.is_empty())
}
