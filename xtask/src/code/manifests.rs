//! What the `Cargo.toml` of a crate and the configuration of the tools may say (ARC-2.2, TEC-1.3, TEC-2.1, TST-1.1).

use toml::{Table, Value};

use crate::finding::Finding;
use crate::repository::Page;

const ROOT: &str = "Cargo.toml";
/// The kinds of dependency, also inside `[target.….]`.
const DEPENDENCIES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
/// What replaces a library by another code.
const REPLACES: [&str; 3] = ["patch", "replace", "source"];
/// The library of dates. With another feature it reads the time zones of the system, and Cargo gives the features that
/// one crate asks for to all of them.
const DATES: &str = "jiff";

pub(crate) fn check_manifests(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages.iter().filter(|page| name_of(&page.path) == ROOT) {
        let faults = match page.content.parse::<Table>() {
            Ok(manifest) if page.path == ROOT => faults_of_any(&manifest),
            Ok(manifest) => faults_of_any(&manifest)
                .into_iter()
                .chain(faults_of_crate(&manifest))
                .collect(),
            Err(error) => vec![("TEC-1.3", error.to_string())],
        };
        findings.extend(
            faults
                .into_iter()
                .map(|(rule, reason)| Finding::new(rule, &page.path, reason)),
        );
    }
    findings.extend(pages.iter().filter_map(configuration));
    findings
}

/// A rule and how it is broken.
type Fault = (&'static str, String);

fn faults_of_any(manifest: &Table) -> Vec<Fault> {
    let replaced = REPLACES.iter().filter(|name| manifest.contains_key(**name));
    let mut faults: Vec<Fault> = replaced
        .map(|name| {
            (
                "TEC-4.1",
                format!("`[{name}]` puts another code in the place of a library"),
            )
        })
        .collect();
    if names_flags(manifest) {
        faults.push(("TEC-1.3", "`rustflags` may silence the compiler".to_owned()));
    }
    faults
}

fn faults_of_crate(manifest: &Table) -> Vec<Fault> {
    let mut faults = Vec::new();
    let lints = manifest
        .get("lints")
        .and_then(|lints| lints.get("workspace"));
    if lints.and_then(Value::as_bool) != Some(true) {
        let reason =
            "it does not take the lints of the workspace: `[lints]` with `workspace = true`";
        faults.push(("TEC-1.3", reason.to_owned()));
    }
    let package = manifest.get("package").and_then(Value::as_table);
    for key in package
        .into_iter()
        .flat_map(Table::keys)
        .filter(|key| key.starts_with("auto"))
    {
        faults.push((
            "TST-1.1",
            format!("`{key}` leaves out files that Cargo would build by itself"),
        ));
    }
    if leaves_tests_out(manifest) {
        let reason = "`test = false` or `harness = false` leaves its tests out of the suite";
        faults.push(("TST-1.1", reason.to_owned()));
    }
    for library in own_versions(manifest) {
        let reason =
            format!("`{library}` has a version of its own: `{library} = {{ workspace = true }}`");
        faults.push(("TEC-2.1", reason));
    }
    if changes_dates(manifest) {
        let reason = format!(
            "it may give back to `{DATES}` the time zones of the system: only `{DATES}.workspace = true`, and its features are in the root"
        );
        faults.push(("ARC-2.2", reason));
    }
    faults
}

fn name_of(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The format has no configuration, Cargo only its short names, and clippy that of the root. That of a crate of the
/// layers without input or output is seen by `architecture::check_pure_crates`.
fn configuration(page: &Page) -> Option<Finding> {
    let path = page.path.as_str();
    let reason = match name_of(path) {
        "rustfmt.toml" | ".rustfmt.toml" => "the format is that of the tool, without configuration",
        ".clippy.toml" => "the configuration of clippy is `clippy.toml`",
        "clippy.toml" if path != "clippy.toml" && !path.starts_with("crates/") => {
            "clippy has one configuration"
        }
        _ if path == ".cargo/config.toml" => {
            let only_names = page
                .content
                .parse::<Table>()
                .is_ok_and(|content| content.keys().all(|key| key == "alias"));
            if only_names {
                return None;
            }
            "it may have only `[alias]`: anything else changes how the code is built and checked"
        }
        _ if path.starts_with(".cargo/") || path.contains("/.cargo/") => {
            "Cargo has one configuration"
        }
        _ => return None,
    };
    Some(Finding::new("TEC-1.3", path, reason))
}

/// At any depth: `[profile.dev] rustflags`, `[build] rustflags`.
fn names_flags(table: &Table) -> bool {
    table
        .iter()
        .any(|(key, value)| key == "rustflags" || value.as_table().is_some_and(names_flags))
}

fn leaves_tests_out(manifest: &Table) -> bool {
    let no = |target: &Value, key: &str| target.get(key).and_then(Value::as_bool) == Some(false);
    let library = manifest.get("lib").into_iter();
    let others = ["bin", "test"]
        .into_iter()
        .filter_map(|kind| manifest.get(kind)?.as_array());
    let mut targets = library.chain(others.flatten());
    targets.any(|target| no(target, "test") || no(target, "harness"))
}

/// What the crate names, of any kind and for any system.
fn dependencies(manifest: &Table) -> impl Iterator<Item = (&String, &Value)> {
    let by_system = manifest.get("target").and_then(Value::as_table);
    let systems = by_system
        .into_iter()
        .flat_map(Table::values)
        .filter_map(Value::as_table);
    let tables = std::iter::once(manifest).chain(systems);
    let lists = tables.flat_map(|table| {
        DEPENDENCIES
            .iter()
            .filter_map(|kind| table.get(*kind)?.as_table())
    });
    lists.flatten()
}

/// The libraries that do not come from the workspace. A crate of this repository comes by its path.
fn own_versions(manifest: &Table) -> Vec<&str> {
    dependencies(manifest)
        .filter(|(_, value)| {
            let of_workspace = value.get("workspace").and_then(Value::as_bool) == Some(true);
            let of_here = value.get("path").is_some() && value.get("version").is_none();
            !of_workspace && !of_here
        })
        .map(|(name, _)| name.as_str())
        .collect()
}

/// Whether it says anything of the library of dates besides that it comes from the workspace, or names it in a feature.
fn changes_dates(manifest: &Table) -> bool {
    let says_more = dependencies(manifest)
        .filter(|(name, _)| *name == DATES)
        .filter_map(|(_, value)| value.as_table())
        .any(|value| value.keys().any(|key| key != "workspace"));
    let features = manifest.get("features").and_then(Value::as_table);
    let mut given = features
        .into_iter()
        .flat_map(Table::values)
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(Value::as_str);
    says_more || given.any(|feature| feature.contains(DATES))
}
