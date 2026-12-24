//! The order is that of the table of the specification (ARC-2.1).

use std::collections::BTreeSet;

use super::order::{Order, PATH};
use crate::finding::{Difference, Finding};

const OVERVIEW: &str = "spec/architecture/overview.md";

/// `before` is the order of the main branch. Without it, the change makes the whole order.
pub(crate) fn compare_crates(
    order: &Order,
    before: Option<&Order>,
    overview: &str,
) -> Vec<Difference> {
    let in_table = table(overview);
    let in_order: BTreeSet<(u8, String)> = order
        .crates()
        .map(|(layer, name)| (layer, name.to_owned()))
        .collect();
    let difference = |name: &str, reason: String| Difference {
        finding: Finding::new("ARC-2.1", PATH, reason),
        touched: before.is_none_or(|before| before.layer_of(name) != order.layer_of(name)),
    };
    let missing = in_table.difference(&in_order).map(|(layer, name)| {
        difference(
            name,
            format!("{OVERVIEW} has {name} in layer {layer}, and it does not"),
        )
    });
    let extra = in_order.difference(&in_table).map(|(layer, name)| {
        difference(
            name,
            format!("it has {name} in layer {layer}, and {OVERVIEW} does not"),
        )
    });
    missing.chain(extra).collect()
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
