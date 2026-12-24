//! The pages of the specification, read as the tests need them.

use std::path::{Path, PathBuf};

use crate::texts::Language;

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

/// Every text of `texts.md` in one language, with the key that the catalogs give it.
pub(super) fn texts(language: Language) -> Vec<(String, String)> {
    let page = page("spec/reference/texts.md");
    let mut texts = Vec::new();
    let of = |english: &str, spanish: &str| match language {
        Language::English => english.to_owned(),
        Language::Spanish => spanish.to_owned(),
    };
    let mut error = String::new();
    for row in rows(section(&page, "## TXT-2", "`{reason}` of the case")) {
        if !row[0].is_empty() {
            let (code, case) = row[0].split_once("`,").unwrap_or((row[0], ""));
            let code = code.trim_matches('`').to_lowercase();
            let case = case.trim().replace(", ", "-").replace(' ', "-");
            error = [code, case].join(".").trim_end_matches('.').to_owned();
        }
        texts.push((format!("{error}.{}", row[1]), of(row[2], row[3])));
    }
    for row in rows(section(&page, "`{reason}` of the case", "## TXT-4")) {
        texts.push((quoted(row[0])[0].to_owned(), of(row[1], row[2])));
    }
    for (from, to, group) in [
        ("| Key of the configuration", "| Argument of", "admitted"),
        ("| Argument of", "- **TXT-4.2", "argument"),
    ] {
        for row in rows(&format!("\n{}", section(&page, from, to))) {
            if row.len() == 3 && row[0].starts_with("`inside.") {
                texts.push((quoted(row[0])[0].to_owned(), of(row[1], row[2])));
            } else if row.len() == 4 && row[0].starts_with('`') {
                let key = quoted(row[0])[0].replace(' ', "-");
                texts.push((format!("{group}.{key}"), of(row[2], row[3])));
            }
        }
    }
    texts.sort();
    texts
}
