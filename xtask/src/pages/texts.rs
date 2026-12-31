//! The catalogs of the program are the texts of the specification, one by one (TXT-1.4).

mod page;

use super::catalogs::{Texts, read};
use crate::finding::{Difference, Finding};
use crate::problem::Problem;
use crate::repository::{Page, Repository};
use page::{Said, Since};

const RULE: &str = "TXT-1.4";
const PAGE: &str = "spec/reference/texts.md";
/// Of each language, in the order of the last cells of each row.
const CATALOGS: [&str; 2] = [
    "crates/nucifraga/src/texts/en.toml",
    "crates/nucifraga/src/texts/es.toml",
];

/// The texts that only one side has, or that each has in its own way. They change first in the specification, also to
/// be taken away, so they stop only a change that touches the catalogs (FLU-3.3). What the program does not have yet, or
/// has still as an earlier version said it, stops nobody: a version is built in several changes, and its release looks
/// at it ([`missing_texts`]). `files` are those of the change.
pub(crate) fn compare_texts(
    repository: &Repository,
    files: &[String],
) -> Result<Vec<Difference>, Problem> {
    let touches = files.iter().any(|file| CATALOGS.contains(&file.as_str()));
    let mut differences = Vec::new();
    for (path, said, written) in both_sides(repository)? {
        let mut tell = |reason: String, touched: bool| {
            let finding = Finding::new(RULE, path, reason);
            differences.push(Difference { finding, touched });
        };
        for (key, texts) in &said {
            let place = place(texts, written.get(key));
            match (place, texts.last()) {
                (Place::Absent, _) => {
                    tell(format!("it does not have `{key}`, and {PAGE} does"), false)
                }
                (Place::Unknown, _) => tell(format!("`{key}` is not what {PAGE} says"), touches),
                (Place::At(at), Some((last, _))) if at < *last => {
                    tell(
                        format!(
                            "`{key}` is still that of before, and {PAGE} has another one from {last}"
                        ),
                        false,
                    );
                }
                (Place::At(_), _) => {}
            }
        }
        for key in written.keys().filter(|key| !said.contains_key(*key)) {
            tell(format!("it has `{key}`, and {PAGE} does not"), touches);
        }
    }
    Ok(differences)
}

/// The texts that this version, `0.2.0`, or one before brings and the program does not have. It fails if the version
/// has another form.
pub(crate) fn missing_texts(
    repository: &Repository,
    version: &str,
) -> Result<Vec<Finding>, Problem> {
    let released = Since::of_version(version)
        .ok_or_else(|| Problem::new(version, "it is not a version, as `0.2.0`"))?;
    let mut findings = Vec::new();
    for (path, said, written) in both_sides(repository)? {
        for (key, texts) in &said {
            let of_release = texts.iter().rfind(|(since, _)| *since <= released);
            let Some((wanted, _)) = of_release else {
                continue;
            };
            let is_there = matches!(place(texts, written.get(key)), Place::At(at) if at >= *wanted);
            if !is_there {
                let reason = format!("`{key}` is not there as {PAGE} says for {released}");
                findings.push(Finding::new(RULE, path, reason));
            }
        }
    }
    Ok(findings)
}

/// Where a text of the program is among those that the page has for its key.
enum Place {
    /// The program does not have it.
    Absent,
    /// It is none of them.
    Unknown,
    /// It is that of this version.
    At(Since),
}

/// If two versions say the same, it is that of the last one.
fn place(texts: &[(Since, String)], written: Option<&String>) -> Place {
    let Some(written) = written else {
        return Place::Absent;
    };
    let same = texts.iter().rfind(|(_, text)| text == written);
    same.map_or(Place::Unknown, |(since, _)| Place::At(*since))
}

/// Each catalog with its texts in the specification and in the program. One that is not there has none.
fn both_sides(repository: &Repository) -> Result<Vec<(&'static str, Said, Texts)>, Problem> {
    let said = page::read(&repository.read(PAGE)?)?;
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
