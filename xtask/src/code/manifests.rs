//! What the `Cargo.toml` of a crate and the configuration of the tools may say (TEC-1.3, TEC-2.1, TST-1.1).

use toml::{Table, Value};

use crate::finding::Finding;
use crate::repository::Page;

const ROOT: &str = "Cargo.toml";
/// The kinds of dependency, also inside `[target.….]`.
const DEPENDENCIES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
/// What replaces a library by another code.
const REPLACES: [&str; 3] = ["patch", "replace", "source"];

pub(crate) fn check_manifests(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages.iter().filter(|page| name_of(&page.path) == ROOT) {
        let manifest = match page.content.parse::<Table>() {
            Ok(manifest) => manifest,
            Err(error) => {
                findings.push(Finding::new("TEC-1.3", &page.path, error.to_string()));
                continue;
            }
        };
        let mut refuse =
            |rule, reason: String| findings.push(Finding::new(rule, &page.path, reason));
        for name in REPLACES.iter().filter(|name| manifest.contains_key(**name)) {
            refuse(
                "TEC-4.1",
                format!("`[{name}]` puts another code in the place of a library"),
            );
        }
        if names_flags(&manifest) {
            refuse("TEC-1.3", "`rustflags` may silence the compiler".to_owned());
        }
        if page.path == ROOT {
            continue;
        }
        let lints = manifest
            .get("lints")
            .and_then(|lints| lints.get("workspace"));
        if lints.and_then(Value::as_bool) != Some(true) {
            let reason =
                "it does not take the lints of the workspace: `[lints]` with `workspace = true`";
            refuse("TEC-1.3", reason.to_owned());
        }
        if leaves_tests_out(&manifest) {
            refuse(
                "TST-1.1",
                "`test = false` or `harness = false` leaves its tests out of the suite".to_owned(),
            );
        }
        for library in own_versions(&manifest) {
            refuse(
                "TEC-2.1",
                format!(
                    "`{library}` has a version of its own: `{library} = {{ workspace = true }}`"
                ),
            );
        }
    }
    findings.extend(pages.iter().filter_map(configuration));
    findings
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

/// The libraries that do not come from the workspace. A crate of this repository comes by its path.
fn own_versions(manifest: &Table) -> Vec<&str> {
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
    lists
        .flatten()
        .filter(|(_, value)| {
            let of_workspace = value.get("workspace").and_then(Value::as_bool) == Some(true);
            let of_here = value.get("path").is_some() && value.get("version").is_none();
            !of_workspace && !of_here
        })
        .map(|(name, _)| name.as_str())
        .collect()
}
