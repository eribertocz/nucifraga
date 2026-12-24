//! What `.claude/settings.json` denies to the agents (FLU-3.5).

use serde_json::Value;

use crate::tests::invented::this_repository;

/// Whether a pattern, with `*` as any text, is the whole of a call.
fn fits(pattern: &str, call: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == call,
        Some((start, rest)) => call.strip_prefix(start).is_some_and(|after| {
            let mut left = after.chars();
            let mut shorter = std::iter::from_fn(|| left.next().map(|_| left.as_str().to_owned()));
            fits(rest, after) || shorter.any(|after| fits(rest, &after))
        }),
    }
}

fn is_denied(call: &str) -> bool {
    let settings: Value =
        serde_json::from_str(&this_repository().read(".claude/settings.json").unwrap()).unwrap();
    let denied = settings["permissions"]["deny"].as_array().unwrap();
    denied.iter().filter_map(Value::as_str).any(|pattern| {
        let pattern = pattern
            .strip_prefix("Bash(")
            .and_then(|rest| rest.strip_suffix(')'))
            .unwrap_or(pattern);
        fits(pattern, call)
    })
}

#[test]
fn flu_3_5_what_only_the_maintainer_does_is_denied() {
    for call in [
        "gh pr merge 3 --squash",
        "gh pr merge",
        "gh pr review --approve",
        "gh pr review 3 --approve",
        "git tag v0.1.0",
        "git tag",
        "gh release create v0.1.0",
        "gh release delete v0.1.0",
        "git push origin main",
        "git push origin HEAD:main",
        "git push origin HEAD:refs/heads/main",
        "git push --force origin a",
        "git push origin a --force",
        "git push -f origin a",
        "git push origin +a",
        "git push --delete origin a",
        "git push origin --delete a",
        "git push origin :a",
        "git push --mirror origin",
        "gh workflow run ci.yml",
        "gh run rerun 7",
        "gh api -X POST repos/a/b/actions/runs/7/rerun",
        "gh api -X POST repos/a/b/actions/workflows/ci.yml/dispatches",
        "gh api repos/a/b/actions/runs/7/approve",
        "gh secret set KEY",
        "gh variable set KEY",
        "gh ruleset list",
        "gh repo edit",
        "gh api -X PUT repos/a/b/pulls/3/merge",
        "gh api repos/a/b/rulesets",
        "gh api repos/a/b/branches/main/protection",
        "gh api graphql -f query=a",
        "gh api -X DELETE repos/a/b/issues/3",
        "curl https://example.com",
        "wget https://example.com",
        "mcp__github__merge_pull_request",
        "mcp__github__create_release",
        "mcp__github__run_workflow",
    ] {
        assert!(is_denied(call), "{call} is not denied");
    }
}

#[test]
fn flu_3_5_what_an_agent_needs_is_not_denied() {
    for call in [
        "cargo xtask check",
        "cargo xtask check tests",
        "python3 tools/all.py",
        "git push -u origin issue-3-a",
        "git commit -m a",
        "gh api repos/a/b/issues/3",
        "gh release view v0.1.0",
        "git fetch origin main",
    ] {
        assert!(!is_denied(call), "{call} is denied");
    }
}
