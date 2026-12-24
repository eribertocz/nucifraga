//! The order is that of the table of the specification (ARC-2.1).

use std::collections::BTreeSet;

use super::order::{Order, PATH};
use crate::finding::Finding;

const OVERVIEW: &str = "spec/architecture/overview.md";

/// It looks at the page itself, so a change of only the specification that moves a crate says it at once.
pub(crate) fn check_table(order: &Order, overview: &str) -> Vec<Finding> {
    let in_table = table(overview);
    let in_order: BTreeSet<(u8, String)> = order
        .crates()
        .map(|(layer, name)| (layer, name.to_owned()))
        .collect();
    let mut findings = Vec::new();
    for (layer, name) in in_table.difference(&in_order) {
        findings.push(Finding::new(
            "ARC-2.1",
            PATH,
            format!("{OVERVIEW} has {name} in layer {layer}, and it does not"),
        ));
    }
    for (layer, name) in in_order.difference(&in_table) {
        findings.push(Finding::new(
            "ARC-2.1",
            PATH,
            format!("it has {name} in layer {layer}, and {OVERVIEW} does not"),
        ));
    }
    findings
}

/// The rows `| <layer> | <crates> | <what they own> |`. A name that begins with `-` continues `nucifraga`.
fn table(overview: &str) -> BTreeSet<(u8, String)> {
    let mut crates = BTreeSet::new();
    let (_, after) = overview.split_once("## ARC-2 ").unwrap_or_default();
    for row in after.lines().take_while(|line| !line.starts_with("## ")) {
        let mut cells = row.split('|').skip(1).map(str::trim);
        let layer = cells.next().and_then(|cell| cell.parse().ok());
        let (Some(layer), Some(names)) = (layer, cells.next()) else {
            continue;
        };
        for name in names.split(',').map(|name| name.trim().trim_matches('`')) {
            let whole = if name.starts_with('-') {
                format!("nucifraga{name}")
            } else {
                name.to_owned()
            };
            crates.insert((layer, whole));
        }
    }
    crates
}
