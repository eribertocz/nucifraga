//! The tables of the page of texts: those of the first version, and those that each later one brings.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::PAGE;
use crate::problem::Problem;

/// The title of the first cell of each table that has texts, and the group of its keys.
const TABLES: [(&str, &str); 4] = [
    ("Code, case", ""),
    ("Key", ""),
    ("Key of the configuration", "admitted."),
    ("Argument of a command", ARGUMENT),
];
/// Its rows say in which version each one begins.
const ARGUMENT: &str = "argument.";
/// How the title of a table of a later version begins: `From 0.2: key`.
const LATER: &str = "From ";

/// The version in which a text begins, by its first two numbers.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) struct Since(u64, u64);

impl Since {
    /// What is there from the beginning.
    const ALWAYS: Self = Self(0, 0);

    /// Of `0.2`, and of nothing else.
    fn read(text: &str) -> Option<Self> {
        let (major, minor) = text.split_once('.')?;
        Some(Self(major.parse().ok()?, minor.parse().ok()?))
    }

    /// Of a whole version, `0.2.0`.
    pub(super) fn of_version(version: &str) -> Option<Self> {
        let (minor, _) = version.match_indices('.').nth(1)?;
        Self::read(version.get(..minor)?)
    }
}

impl fmt::Display for Since {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}", self.0, self.1)
    }
}

/// By its key, each text with its version, in their order: the last one takes the place of those before.
pub(super) type Said = BTreeMap<String, Vec<(Since, String)>>;

/// A table that has texts.
#[derive(Clone, Copy)]
struct Table {
    group: &'static str,
    since: Since,
}

impl Table {
    /// By the title of its first cell. Nothing, if it is one without texts; it fails if it is one of a later version
    /// that is not known.
    fn of(title: &str) -> Result<Option<Self>, Problem> {
        let group = |title: &str| {
            let same = |one: &&(&str, &str)| one.0.eq_ignore_ascii_case(title);
            TABLES.iter().find(same).map(|(_, group)| *group)
        };
        let Some(later) = title.strip_prefix(LATER) else {
            let since = Since::ALWAYS;
            return Ok(group(title).map(|group| Self { group, since }));
        };
        let known = later.split_once(": ").and_then(|(version, title)| {
            let (group, since) = (group(title)?, Since::read(version)?);
            Some(Self { group, since })
        });
        let reason = || format!("this table is of no known texts: {title}");
        known.map(Some).ok_or_else(|| Problem::new(PAGE, reason()))
    }

    /// When the text of a row begins.
    fn begins(self, cells: &[&str]) -> Option<Since> {
        if self.group == ARGUMENT {
            Since::read(cells.get(1)?).map(|since| since.max(self.since))
        } else {
            Some(self.since)
        }
    }
}

/// The texts of the page in each language, by the key that the catalogs give them. It fails if a row of its tables
/// cannot be read or a key is there twice for the same version.
pub(super) fn read(page: &str) -> Result<[Said; 2], Problem> {
    let mut said = [Said::new(), Said::new()];
    let mut seen = BTreeSet::new();
    // How many cells the rows of this table have, and what it is if it has texts.
    let mut table = None;
    let mut error = String::new();
    for line in page.lines() {
        let Some(row) = line.strip_prefix('|') else {
            table = None;
            continue;
        };
        let row = row.strip_suffix('|').unwrap_or(row);
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let Some((columns, known)) = table else {
            let title = cells.first().copied().unwrap_or_default();
            table = Some((cells.len(), Table::of(title)?));
            continue;
        };
        let Some(known) = known.filter(|_| !row.starts_with("---")) else {
            continue;
        };
        let bad = |reason: &str| Problem::new(PAGE, format!("{reason}: {line}"));
        let (since, (key, both)) = Some(cells.as_slice())
            .filter(|cells| cells.len() == columns)
            .and_then(|cells| {
                let since = known.begins(cells)?;
                Some((since, row_of_texts(cells, known.group, &mut error)?))
            })
            .ok_or_else(|| bad("this row of texts cannot be read"))?;
        if !seen.insert((known.since, key.clone())) {
            return Err(bad("this text is there twice"));
        }
        for (said, text) in said.iter_mut().zip(both) {
            let texts = said.entry(key.clone()).or_default();
            texts.push((since, text.to_owned()));
            texts.sort_by_key(|(since, _)| *since);
        }
    }
    if said.iter().any(Said::is_empty) {
        return Err(Problem::new(PAGE, "it has no table of texts"));
    }
    Ok(said)
}

/// The key of a row and its text in each language. `error` is the one that the rows of its parts continue.
fn row_of_texts<'a>(
    cells: &[&'a str],
    group: &str,
    error: &mut String,
) -> Option<(String, [&'a str; 2])> {
    if let [
        case,
        part @ ("happened" | "not_done" | "next"),
        english,
        spanish,
    ] = cells
    {
        if !case.is_empty() {
            *error = key_of_error(case);
        }
        return Some((format!("{error}.{part}"), [english, spanish]));
    }
    let [key, .., english, spanish] = cells else {
        return None;
    };
    let key = key.strip_prefix('`')?.strip_suffix('`')?;
    let key = format!("{group}{}", key.replace(' ', "-"));
    Some((key, [english, spanish]))
}

/// `` `NUC_A`, one thing, new `` is `nuc_a.one-thing-new`.
fn key_of_error(case: &str) -> String {
    let (code, case) = case.split_once(',').unwrap_or((case, ""));
    let code = code.trim_matches('`').to_lowercase();
    let words: Vec<&str> = case
        .split([',', ' '])
        .filter(|one| !one.is_empty())
        .collect();
    if words.is_empty() {
        code
    } else {
        format!("{code}.{}", words.join("-"))
    }
}
