//! The direct libraries are those of the specification, with its versions (TEC-2, TEC-4.1).

use std::collections::BTreeMap;

use super::Manifest;
use crate::architecture::Member;
use crate::finding::{Difference, Finding};

const PAGE: &str = "spec/engineering/technology.md";
const RULE: &str = "TEC-4.1";

/// What TEC-2 says of a library.
#[derive(Debug, Default, Eq, PartialEq)]
struct Allowed {
    /// Without it, the specification fixes the version later.
    version: Option<String>,
    only_for_tests: bool,
}

/// What each of these does is written by us (TEC-2.2), or was discarded in TEC-2.
const NEVER: [&str; 16] = [
    "async-openai",
    "aws-sdk-s3",
    "jsonwebtoken",
    "langchain-rust",
    "oauth2",
    "object_store",
    "openai",
    "openidconnect",
    "openssl",
    "passkey",
    "reqwest",
    "rig-core",
    "ring",
    "rust-s3",
    "rust_decimal",
    "webauthn-rs",
];

/// The table of the specification itself has none of them.
pub(crate) fn check_own_work(technology: &str) -> Vec<Finding> {
    let list = closed_list(technology);
    let named = NEVER.iter().filter(|name| list.contains_key(**name));
    named
        .map(|name| {
            Finding::new(
                "TEC-2.2",
                PAGE,
                format!("it admits `{name}`, and what it does is written by us"),
            )
        })
        .collect()
}

/// Each library is asked for with its exact version (TEC-4.2).
pub(crate) fn check_exact(manifest: &Manifest, members: &[Member]) -> Vec<Finding> {
    let reason = |asked: &str| format!("`{asked}` is not an exact version, as `=1.2.3`");
    let loose = manifest
        .libraries()
        .filter(|(_, asked)| !asked.starts_with('='));
    let mut findings: Vec<Finding> = loose
        .map(|(name, asked)| Finding::new("TEC-4.2", format!("Cargo.toml, {name}"), reason(asked)))
        .collect();
    for member in members {
        let named = member
            .dependencies
            .iter()
            .filter(|one| one.source.is_some());
        for library in named.filter(|one| !one.req.starts_with('=')) {
            let place = format!("{}, {}", member.manifest(), library.name);
            findings.push(Finding::new("TEC-4.2", place, reason(&library.req)));
        }
    }
    findings
}

/// The libraries of the workspace and those of each crate against the closed list. `before` is the workspace of the
/// main branch, and `files` those that the change touches.
pub(crate) fn compare_libraries(
    technology: &str,
    manifest: &Manifest,
    before: Option<&Manifest>,
    members: &[Member],
    files: &[String],
) -> Vec<Difference> {
    let list = closed_list(technology);
    let mut differences = Vec::new();
    for (name, asked) in manifest.libraries() {
        let version = asked.trim_start_matches('=');
        let (rule, reason) = match list.get(name).map(|allowed| allowed.version.as_deref()) {
            None => (RULE, format!("it is not in the closed list of {PAGE}")),
            Some(Some(fixed)) if fixed != version => (
                "TEC-2.1",
                format!("it asks for {version}, and {PAGE} says {fixed}"),
            ),
            Some(_) => continue,
        };
        differences.push(Difference {
            finding: Finding::new(rule, format!("Cargo.toml, {name}"), reason),
            touched: before.and_then(|before| before.version_of(name)) != Some(asked),
        });
    }
    for member in members {
        let touched = files.contains(&member.manifest());
        for library in member
            .dependencies
            .iter()
            .filter(|one| one.source.is_some())
        {
            let name = &library.name;
            let reason = match list.get(name) {
                None => format!("`{name}` is not in the closed list of {PAGE}"),
                Some(allowed) if allowed.only_for_tests && !library.is_only_for_tests() => {
                    format!("`{name}` is only for tests")
                }
                Some(_) => continue,
            };
            let finding = Finding::new(RULE, &member.name, reason);
            differences.push(Difference { finding, touched });
        }
    }
    differences
}

/// The table of TEC-2, and the sentence below it with those of tests.
fn closed_list(technology: &str) -> BTreeMap<String, Allowed> {
    let mut list = BTreeMap::new();
    for cells in rows(section(technology, "## TEC-2 ")).skip(1) {
        let [names, versions, ..] = cells.as_slice() else {
            continue;
        };
        let mut versions = versions.split(',').map(str::trim);
        for name in names.split(',') {
            let name = name.split_whitespace().next().unwrap_or_default();
            let version = versions
                .next()
                .filter(|text| text.starts_with(|one: char| one.is_ascii_digit()));
            list.insert(
                name.to_owned(),
                Allowed {
                    version: version.map(str::to_owned),
                    only_for_tests: false,
                },
            );
        }
    }
    let tests = technology
        .lines()
        .find_map(|line| line.strip_prefix("Only for tests: "));
    for library in tests.unwrap_or_default().trim_end_matches('.').split(',') {
        if let Some((name, version)) = library.trim().split_once(' ') {
            list.insert(
                name.to_owned(),
                Allowed {
                    version: Some(version.to_owned()),
                    only_for_tests: true,
                },
            );
        }
    }
    list
}

/// Those that depend on one person are used in one single crate, also if only its tests use them, whatever the order of the crates admits (TEC-4.5).
pub(crate) fn check_single_crate(technology: &str, members: &[Member]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for cells in rows(section(technology, "- **TEC-4.5.**")).skip(1) {
        let Some(library) = cells
            .first()
            .and_then(|cell| cell.split_whitespace().next())
        else {
            continue;
        };
        let users: Vec<&str> = members
            .iter()
            .filter(|member| !member.is_tool())
            .filter(|member| member.dependencies.iter().any(|one| one.name == library))
            .map(|member| member.name.as_str())
            .collect();
        if users.len() > 1 {
            findings.push(Finding::new(
                "TEC-4.5",
                library,
                format!(
                    "it depends on one person and more than one crate uses it: {}",
                    users.join(", ")
                ),
            ));
        }
    }
    findings
}

/// From the line that begins so to the next heading.
fn section<'a>(page: &'a str, begins: &str) -> &'a str {
    let after = page.split_once(begins).map_or("", |(_, after)| after);
    after
        .split_once("\n## ")
        .map_or(after, |(section, _)| section)
}

/// The cells of each row, without the line below the titles.
fn rows(section: &str) -> impl Iterator<Item = Vec<&str>> {
    section
        .lines()
        .filter_map(|line| line.trim().strip_prefix('|')?.strip_suffix('|'))
        .filter(|line| !line.starts_with("---"))
        .map(|line| line.split('|').map(str::trim).collect())
}
