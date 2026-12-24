//! The messages of the commits (FLU-3.2) and what they explain (PRF-1.4).

use std::collections::BTreeMap;

use super::Branch;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

const TYPES: [&str; 11] = [
    "build", "chore", "ci", "docs", "feat", "fix", "perf", "refactor", "revert", "style", "test",
];

/// The characters that git writes between commits and between their parts.
const END: char = '\u{1e}';
const PART: char = '\u{1f}';

/// A commit of a change.
pub(crate) struct Commit {
    pub(crate) hash: String,
    pub(crate) message: String,
}

/// Those since `base`, without the ones that only join two branches.
pub(super) fn read(repository: &Repository, base: &str) -> Result<Vec<Commit>, Problem> {
    let range = format!("{base}..HEAD");
    let format = format!("--format=%H{PART}%B{END}");
    let log = process::read(&mut repository.git(["log", "--no-merges", &format, &range]))?;
    let commits = log
        .split(END)
        .filter_map(|text| text.trim_start().split_once(PART));
    Ok(commits
        .map(|(hash, message)| Commit {
            hash: hash.to_owned(),
            message: message.to_owned(),
        })
        .collect())
}

pub(crate) fn check_commits(commits: &[Commit], branch: &Branch) -> Vec<Finding> {
    let mut findings = Vec::new();
    for commit in commits {
        let title = commit.message.lines().next().unwrap_or_default();
        let place = format!("commit {}", commit.hash.get(..10).unwrap_or(&commit.hash));
        if !is_conventional(title) {
            let reason =
                "its first line is not `type(area): what it does`, of Conventional Commits";
            findings.push(Finding::new("FLU-3.2", &place, reason));
        }
        if let Branch::Issue(number) = branch
            && !names(&commit.message, *number)
        {
            findings.push(Finding::new(
                "FLU-3.2",
                &place,
                format!("it does not name its issue, #{number}"),
            ));
        }
    }
    findings
}

fn is_conventional(title: &str) -> bool {
    let Some((start, text)) = title.split_once(": ") else {
        return false;
    };
    let start = start.strip_suffix('!').unwrap_or(start);
    let kind = match start.split_once('(') {
        Some((kind, area)) => match area.strip_suffix(')') {
            Some(area) if !area.is_empty() && !area.contains(['(', ')']) => kind,
            _ => return false,
        },
        None => start,
    };
    TYPES.contains(&kind) && !text.trim().is_empty() && !text.starts_with(' ')
}

/// Whether a text has `#3`, and not as part of `#31`.
fn names(message: &str, issue: u64) -> bool {
    let issue = issue.to_string();
    message.split('#').skip(1).any(|rest| {
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        digits == issue
    })
}

/// The measures that the change makes worse, with the reason that somebody wrote in a commit: a line
/// `Slower: <measure>: <reason>`.
pub(crate) fn reasons_for_slower(commits: &[Commit]) -> BTreeMap<String, String> {
    let lines = commits.iter().flat_map(|commit| commit.message.lines());
    lines
        .filter_map(|line| line.strip_prefix("Slower: ")?.split_once(": "))
        .filter(|(_, reason)| !reason.trim().is_empty())
        .map(|(measure, reason)| (measure.to_owned(), reason.trim().to_owned()))
        .collect()
}
