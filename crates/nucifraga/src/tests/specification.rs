//! The pages of the specification, read as the tests need them.

use std::path::{Path, PathBuf};

pub(super) fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub(super) fn page(path: &str) -> String {
    std::fs::read_to_string(repository().join(path)).unwrap()
}

/// What goes between two titles, or from the first one to the end.
pub(super) fn section<'a>(page: &'a str, from: &str, to: &str) -> &'a str {
    let (_, rest) = page.split_once(from).unwrap();
    rest.split_once(to).map_or(rest, |(inside, _)| inside)
}

/// The cells of each row of the tables, without their titles.
pub(super) fn rows(text: &str) -> Vec<Vec<&str>> {
    let lines: Vec<&str> = text.lines().collect();
    let titles = |at: usize| {
        lines
            .get(at.saturating_add(1))
            .is_some_and(|next| next.starts_with("|---"))
    };
    let rows = lines
        .iter()
        .enumerate()
        .filter(|(at, line)| line.starts_with('|') && !line.starts_with("|---") && !titles(*at));
    rows.map(|(_, line)| {
        let inside = line.strip_prefix('|').unwrap().strip_suffix('|').unwrap();
        inside.split('|').map(str::trim).collect()
    })
    .collect()
}

/// The words between backticks.
pub(super) fn quoted(cell: &str) -> Vec<&str> {
    cell.split('`').skip(1).step_by(2).collect()
}
