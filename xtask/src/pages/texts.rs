//! The catalogs of the program are the texts of the specification, one by one (TXT-1.4).

use super::catalogs::{Texts, read};
use crate::finding::{Difference, Finding};
use crate::problem::Problem;
use crate::repository::{Page, Repository};

const RULE: &str = "TXT-1.4";
const PAGE: &str = "spec/reference/texts.md";
/// Of each language, in the order of the last cells of each row.
const CATALOGS: [&str; 2] = [
    "crates/nucifraga/src/texts/en.toml",
    "crates/nucifraga/src/texts/es.toml",
];

/// The title of the first cell of each table that has texts, and the group of its keys.
const TABLES: [(&str, &str); 4] = [
    ("Code, case", ""),
    ("Key", ""),
    ("Key of the configuration", "admitted."),
    ("Argument of a command", "argument."),
];

/// The texts that only the program has. The specification says each one first, so they are never waited for.
pub(crate) fn check_texts(repository: &Repository) -> Result<Vec<Finding>, Problem> {
    let mut findings = Vec::new();
    for (path, said, written) in both_sides(repository)? {
        let only_here = written.keys().filter(|key| !said.contains_key(*key));
        findings.extend(
            only_here.map(|key| Finding::new(RULE, path, format!("`{key}` is not in {PAGE}"))),
        );
    }
    Ok(findings)
}

/// The texts that the specification has and the program does not, or has in another way. They change there first, so
/// they stop only a change that touches the catalogs (FLU-3.3). `files` are those of the change.
pub(crate) fn compare_texts(
    repository: &Repository,
    files: &[String],
) -> Result<Vec<Difference>, Problem> {
    let touched = files.iter().any(|file| CATALOGS.contains(&file.as_str()));
    let mut differences = Vec::new();
    for (path, said, written) in both_sides(repository)? {
        for (key, text) in &said {
            let reason = match written.get(key) {
                Some(here) if here == text => continue,
                Some(_) => format!("`{key}` is not what {PAGE} says"),
                None => format!("it does not have `{key}`, and {PAGE} does"),
            };
            let finding = Finding::new(RULE, path, reason);
            differences.push(Difference { finding, touched });
        }
    }
    Ok(differences)
}

/// Each catalog with its texts in the specification and in the program. One that is not there has none.
fn both_sides(repository: &Repository) -> Result<Vec<(&'static str, Texts, Texts)>, Problem> {
    let said = of_specification(&repository.read(PAGE)?)?;
    let mut sides = Vec::new();
    for (path, said) in CATALOGS.into_iter().zip(said) {
        let written = if repository.exists(path) {
            let page = Page {
                path: path.to_owned(),
                content: repository.read(path)?,
            };
            read(&page).map_err(|reason| Problem::new(path, reason))?
        } else {
            Texts::new()
        };
        sides.push((path, said, written));
    }
    Ok(sides)
}

/// The texts of the page in each language, by the key that the catalogs give them. It fails if a row of its tables
/// cannot be read or a key is there twice.
fn of_specification(page: &str) -> Result<[Texts; 2], Problem> {
    let mut texts = [Texts::new(), Texts::new()];
    // How many cells the rows of this table have, and the group of its keys if it has texts.
    let mut table = None;
    let mut error = String::new();
    for line in page.lines() {
        let Some(row) = line.strip_prefix('|') else {
            table = None;
            continue;
        };
        let row = row.strip_suffix('|').unwrap_or(row);
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let Some((columns, group)) = table else {
            let title = TABLES
                .iter()
                .find(|(title, _)| cells.first() == Some(title));
            table = Some((cells.len(), title.map(|(_, group)| *group)));
            continue;
        };
        let Some(group) = group.filter(|_| !row.starts_with("---")) else {
            continue;
        };
        let bad = |reason: &str| Problem::new(PAGE, format!("{reason}: {line}"));
        let (key, both) = Some(cells.as_slice())
            .filter(|cells| cells.len() == columns)
            .and_then(|cells| row_of_texts(cells, group, &mut error))
            .ok_or_else(|| bad("this row of texts cannot be read"))?;
        for (texts, text) in texts.iter_mut().zip(both) {
            if texts.insert(key.clone(), text.to_owned()).is_some() {
                return Err(bad("this text is there twice"));
            }
        }
    }
    if texts.iter().any(Texts::is_empty) {
        return Err(Problem::new(PAGE, "it has no table of texts"));
    }
    Ok(texts)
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
