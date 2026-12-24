//! The settings of the host against the rules (FLU-1.4, FLU-3.1). Only the CI reads them (FLU-3.5).

use std::collections::BTreeSet;

use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::finding::Finding;
use crate::problem::Problem;

const PLACE: &str = "settings of the host";
/// The jobs without which nothing is merged: each one waits for all the others of its workflow.
pub(crate) const REQUIRED: [&str; 2] = ["ci", "change"];
/// Tags of versions, as the host names them.
const EVERY_VERSION: [&str; 3] = ["~ALL", "refs/tags/*", "refs/tags/v*"];

/// A rule that the host applies.
#[derive(Deserialize)]
struct Rule {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    parameters: Parameters,
}

#[derive(Default, Deserialize)]
struct Parameters {
    #[serde(default)]
    allowed_merge_methods: Vec<String>,
    #[serde(default)]
    required_status_checks: Vec<StatusCheck>,
}

#[derive(Deserialize)]
struct StatusCheck {
    context: String,
}

/// A set of rules in the list of the repository.
#[derive(Deserialize)]
struct Listed {
    id: u64,
    target: String,
    enforcement: String,
}

#[derive(Deserialize)]
struct Set {
    rules: Vec<Rule>,
    conditions: Conditions,
}

#[derive(Deserialize)]
struct Conditions {
    ref_name: References,
}

#[derive(Deserialize)]
struct References {
    include: Vec<String>,
    #[serde(default)]
    exclude: Vec<String>,
}

/// `ask` reads an address of the interface of the host, relative to the repository.
pub(crate) fn check_host(
    ask: impl Fn(&str) -> Result<String, Problem>,
) -> Result<Vec<Finding>, Problem> {
    let mut findings = check_main_branch(&read::<Vec<Rule>>(&ask, "rules/branches/main")?);
    let mut protected = false;
    let mut seen = Vec::new();
    for listed in read::<Vec<Listed>>(&ask, "rulesets")? {
        if listed.target != "tag" {
            continue;
        }
        let set: Set = read(&ask, &format!("rulesets/{}", listed.id))?;
        let names = &set.conditions.ref_name.include;
        let versions = names
            .iter()
            .any(|name| EVERY_VERSION.contains(&name.as_str()));
        let creation = set.rules.iter().any(|rule| rule.kind == "creation");
        // One that leaves tags out does not protect, whatever they are.
        let without = &set.conditions.ref_name.exclude;
        let whole = versions && without.is_empty();
        protected |= listed.enforcement == "active" && whole && creation;
        let rules: Vec<&str> = set.rules.iter().map(|rule| rule.kind.as_str()).collect();
        seen.push(format!(
            "{} for {} except {}: {}",
            listed.enforcement,
            told(names),
            told(without),
            told(&rules)
        ));
    }
    if !protected {
        let reason = format!(
            "anybody who writes may create a tag `v*`; its rules of tags: {}",
            told(&seen)
        );
        findings.push(Finding::new("FLU-3.1", PLACE, reason));
    }
    Ok(findings)
}

fn read<T: DeserializeOwned>(
    ask: impl Fn(&str) -> Result<String, Problem>,
    address: &str,
) -> Result<T, Problem> {
    serde_json::from_str(&ask(address)?).map_err(|error| Problem::new(address, error))
}

/// What the host answered, so that whoever reads the finding sees what to change.
fn told<T: AsRef<str>>(names: &[T]) -> String {
    if names.is_empty() {
        return "none".to_owned();
    }
    let names: Vec<&str> = names.iter().map(AsRef::as_ref).collect();
    names.join(", ")
}

fn check_main_branch(rules: &[Rule]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (kind, rule, reason) in [
        (
            "pull_request",
            "FLU-1.4",
            "the main branch accepts a direct push",
        ),
        (
            "non_fast_forward",
            "FLU-3.1",
            "the main branch can be rewritten",
        ),
        ("deletion", "FLU-3.1", "the main branch can be deleted"),
    ] {
        if !rules.iter().any(|one| one.kind == kind) {
            findings.push(Finding::new(rule, PLACE, reason));
        }
    }
    let methods: Vec<&[String]> = rules
        .iter()
        .filter(|rule| rule.kind == "pull_request")
        .map(|rule| rule.parameters.allowed_merge_methods.as_slice())
        .collect();
    if let Some(first) = methods.first()
        && !methods.iter().any(|allowed| *allowed == ["squash"])
    {
        let reason = format!(
            "a change can be merged without joining it into one commit; its rule admits: {}",
            told(first)
        );
        findings.push(Finding::new("FLU-3.1", PLACE, reason));
    }
    let checks = rules
        .iter()
        .flat_map(|rule| &rule.parameters.required_status_checks);
    let required: BTreeSet<&str> = checks.map(|check| check.context.as_str()).collect();
    for name in REQUIRED.iter().filter(|name| !required.contains(**name)) {
        let reason = format!(
            "a change can be merged without the check `{name}`; it asks for: {}",
            told(&required.iter().copied().collect::<Vec<_>>())
        );
        findings.push(Finding::new("FLU-3.1", PLACE, reason));
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::check_host;
    use crate::problem::Problem;
    use crate::tests::invented::told;

    const BRANCH: &str = r#"[{"type": "deletion"}, {"type": "non_fast_forward"},
        {"type": "pull_request", "parameters": {"allowed_merge_methods": ["squash"]}},
        {"type": "required_status_checks", "parameters": {"required_status_checks": [{"context": "ci"}, {"context": "change"}]}}]"#;
    const SETS: &str = r#"[{"id": 7, "target": "branch", "enforcement": "active"}, {"id": 8, "target": "tag", "enforcement": "active"}]"#;
    const TAGS: &str = r#"{"rules": [{"type": "creation"}], "conditions": {"ref_name": {"include": ["refs/tags/v*"]}}}"#;

    /// The findings with these answers of the host.
    fn check(branch: &str, sets: &str, tags: &str) -> Vec<String> {
        let ask = |address: &str| match address {
            "rules/branches/main" => Ok(branch.to_owned()),
            "rulesets" => Ok(sets.to_owned()),
            "rulesets/8" => Ok(tags.to_owned()),
            other => Err(Problem::new(other, "nobody asks for it")),
        };
        told(&check_host(ask).unwrap())
    }

    fn assert_refused(found: &[String], words: &str) {
        assert!(
            found.len() == 1 && found[0].contains(words),
            "{words}: {found:?}"
        );
    }

    #[test]
    fn flu_1_4_a_main_branch_that_accepts_a_direct_push_is_refused() {
        let found = check(&BRANCH.replace("pull_request", "other"), SETS, TAGS);
        assert_refused(&found, "accepts a direct push (FLU-1.4)");
    }

    #[test]
    fn flu_3_1_each_setting_that_is_missing_is_named() {
        assert_eq!(check(BRANCH, SETS, TAGS), [""; 0]);
        assert_refused(
            &check(&BRANCH.replace("deletion", "other"), SETS, TAGS),
            "deleted",
        );
        assert_refused(
            &check(&BRANCH.replace("non_fast_forward", "other"), SETS, TAGS),
            "rewritten",
        );
        assert_refused(
            &check(
                &BRANCH.replace("[\"squash\"]", "[\"squash\", \"merge\"]"),
                SETS,
                TAGS,
            ),
            "one commit; its rule admits: squash, merge",
        );
        assert_refused(
            &check(&BRANCH.replace("\"ci\"", "\"other\""), SETS, TAGS),
            "`ci`",
        );
        assert_eq!(check("[]", "[]", "").len(), 6);
    }

    #[test]
    fn flu_3_1_only_the_maintainer_creates_tags() {
        assert_refused(&check(BRANCH, "[]", TAGS), "create a tag");
        assert_refused(
            &check(BRANCH, &SETS.replace("active", "disabled"), TAGS),
            "create a tag",
        );
        assert_refused(
            &check(BRANCH, SETS, &TAGS.replace("creation", "update")),
            "active for refs/tags/v* except none: update",
        );
        assert_refused(
            &check(BRANCH, SETS, &TAGS.replace("v*", "trial*")),
            "create a tag",
        );
    }

    #[test]
    fn flu_3_1_a_rule_that_leaves_tags_out_does_not_protect() {
        let without = r#"["refs/tags/v*"]"#;
        for include in ["refs/tags/v*", "~ALL"] {
            let tags = TAGS.replace("refs/tags/v*", include);
            let tags = tags.replace("]}}", &format!("], \"exclude\": {without}}}}}"));
            assert_refused(&check(BRANCH, SETS, &tags), "except refs/tags/v*");
        }
    }

    #[test]
    fn flu_3_1_settings_that_cannot_be_read_are_not_taken_as_good() {
        assert!(check_host(|address| Err(Problem::new(address, "no answer"))).is_err());
        assert!(check_host(|_| Ok("{}".to_owned())).is_err());
    }
}
