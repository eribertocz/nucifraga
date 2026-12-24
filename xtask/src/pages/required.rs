//! The pages that have to exist and what each one has to say.

use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;

/// What a rule asks of a page: that it exists, and that it says these things.
struct Asked {
    rule: &'static str,
    page: &'static str,
    says: &'static [&'static str],
}

const ASKED: [Asked; 16] = [
    asked("ENG-2.2", "README.md", &[]),
    asked("ENG-2.2", "CONTRIBUTING.md", &[]),
    asked("ENG-2.2", "SECURITY.md", &["Report a vulnerability"]),
    asked("ENG-2.2", "CHANGELOG.md", &["## Unreleased"]),
    asked("ENG-2.2", "LICENSE", &["Apache License"]),
    asked("ENG-2.2", "NOTICES", &[]),
    asked(
        "FLU-1.1",
        ".github/ISSUE_TEMPLATE/implementation.md",
        &["## Rules", "## Tests"],
    ),
    asked(
        "FLU-1.6",
        ".github/ISSUE_TEMPLATE/implementation.md",
        &["## Files"],
    ),
    asked(
        "ENG-2.2",
        ".github/ISSUE_TEMPLATE/spec-defect.md",
        &["## Possible readings"],
    ),
    asked(
        "ENG-2.2",
        ".github/ISSUE_TEMPLATE/failure.md",
        &["## Version and system"],
    ),
    asked(
        "FLU-1.3",
        ".github/PULL_REQUEST_TEMPLATE.md",
        &["## Reviews", "| Session | Commit | Result |"],
    ),
    asked(
        "FLU-1.8",
        "AGENTS.md",
        &[".claude/handoff.md", ".claude/lessons.md"],
    ),
    asked("FLU-1.8", ".claude/handoff.md", &[]),
    asked("FLU-1.8", ".claude/lessons.md", &[]),
    asked("FLU-3.4", ".github/CODEOWNERS", &[]),
    asked("ENG-3.2", "contracts/examples", &[]),
];

const fn asked(rule: &'static str, page: &'static str, says: &'static [&'static str]) -> Asked {
    Asked { rule, page, says }
}

const AGENTS: &str = "AGENTS.md";
/// One page, as it is printed.
const LINES_OF_A_PAGE: usize = 60;
const OWNERS: &str = ".github/CODEOWNERS";

pub(crate) fn check_required(repository: &Repository) -> Result<Vec<Finding>, Problem> {
    let mut findings = Vec::new();
    for Asked { rule, page, says } in ASKED {
        if !repository.exists(page) {
            findings.push(Finding::new(rule, page, "it does not exist"));
            continue;
        }
        for words in says {
            if !repository.read(page)?.contains(words) {
                findings.push(Finding::new(
                    rule,
                    page,
                    format!("it does not say `{words}`"),
                ));
            }
        }
    }
    if repository.exists(AGENTS) {
        findings.extend(check_agents(repository, &repository.read(AGENTS)?));
    }
    if repository.exists(OWNERS) {
        findings.extend(check_owners(&repository.read(OWNERS)?));
    }
    Ok(findings)
}

/// It has one page and names files that exist (ENG-2.1).
fn check_agents(repository: &Repository, content: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let lines = content.lines().count();
    if lines > LINES_OF_A_PAGE {
        let reason = format!("it has {lines} lines, and a page has {LINES_OF_A_PAGE}");
        findings.push(Finding::new("ENG-2.1", AGENTS, reason));
    }
    for name in content.split('`').skip(1).step_by(2) {
        let is_path = !name.contains([' ', '<']) && (name.contains('/') || name.ends_with(".md"));
        if is_path && !repository.exists(name) {
            let reason = format!("it names {name}, which does not exist");
            findings.push(Finding::new("ENG-2.1", AGENTS, reason));
        }
    }
    findings
}

/// One line gives everything to one owner, and no later line takes a part away: the last one that fits is the one that counts.
fn check_owners(content: &str) -> Option<Finding> {
    let mut lines = content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let everything = lines.next().is_some_and(|line| {
        let mut words = line.split_whitespace();
        words.next() == Some("*") && words.next().is_some_and(|owner| owner.starts_with('@'))
    });
    let reason = "it has to be one line, `*` and the maintainer";
    (!everything || lines.next().is_some()).then(|| Finding::new("FLU-3.4", OWNERS, reason))
}
