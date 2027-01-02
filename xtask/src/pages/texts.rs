//! The catalogs of the program are the texts of the specification, one by one (TXT-1.4).

mod page;

use super::catalogs::{Texts, read};
use crate::finding::{Difference, Finding};
use crate::problem::Problem;
use crate::repository::{Page, Repository};
use page::{Said, Since};

const RULE: &str = "TXT-1.4";
const PAGE: &str = "spec/reference/texts.md";
/// The catalogs of a program.
struct Program {
    /// Of each language, in the order of the last cells of each row.
    catalogs: [&'static str; 2],
    /// How the keys of the texts that it has to have begin. It may have others of the page.
    has: &'static str,
}

const PROGRAMS: [Program; 2] = [
    Program {
        catalogs: [
            "crates/nucifraga/src/texts/en.toml",
            "crates/nucifraga/src/texts/es.toml",
        ],
        has: "",
    },
    // The separate verifier says what the verification says, and the errors that it can give.
    Program {
        catalogs: ["verify/src/texts/en.json", "verify/src/texts/es.json"],
        has: "audit.",
    },
];

/// A catalog beside the page.
struct Side {
    path: &'static str,
    has: &'static str,
    said: Said,
    written: Texts,
}

impl Side {
    /// The texts of the page that the catalog has, or has to have.
    fn asked(&self) -> impl Iterator<Item = (&String, &Vec<(Since, String)>)> {
        self.said
            .iter()
            .filter(|(key, _)| key.starts_with(self.has) || self.written.contains_key(*key))
    }
}

/// The texts that only one side has, or that each has in its own way. They change first in the specification, also to
/// be taken away, so they stop only a change that touches the catalogs (FLU-3.3). What the program does not have yet, or
/// has still as an earlier version said it, stops nobody: a version is built in several changes, and its release looks
/// at it ([`missing_texts`]). `files` are those of the change.
pub(crate) fn compare_texts(
    repository: &Repository,
    files: &[String],
) -> Result<Vec<Difference>, Problem> {
    let of_programs = || PROGRAMS.iter().flat_map(|program| program.catalogs);
    let touches = files
        .iter()
        .any(|file| of_programs().any(|catalog| catalog == file));
    let mut differences = Vec::new();
    for side in both_sides(repository)? {
        let (path, written) = (side.path, &side.written);
        let mut tell = |reason: String, touched: bool| {
            let finding = Finding::new(RULE, path, reason);
            differences.push(Difference { finding, touched });
        };
        for (key, texts) in side.asked() {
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
        for key in written.keys().filter(|key| !side.said.contains_key(*key)) {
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
    for side in both_sides(repository)? {
        for (key, texts) in side.asked() {
            let of_release = texts.iter().rfind(|(since, _)| *since <= released);
            let Some((wanted, _)) = of_release else {
                continue;
            };
            let is_there =
                matches!(place(texts, side.written.get(key)), Place::At(at) if at >= *wanted);
            if !is_there {
                let reason = format!("`{key}` is not there as {PAGE} says for {released}");
                findings.push(Finding::new(RULE, side.path, reason));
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
fn both_sides(repository: &Repository) -> Result<Vec<Side>, Problem> {
    let page = repository.read(PAGE)?;
    let mut sides = Vec::new();
    for program in PROGRAMS {
        for (path, said) in program.catalogs.into_iter().zip(page::read(&page)?) {
            sides.push(Side {
                path,
                has: program.has,
                said,
                written: written(repository, path)?,
            });
        }
    }
    Ok(sides)
}

fn written(repository: &Repository, path: &str) -> Result<Texts, Problem> {
    if !repository.exists(path) {
        return Ok(Texts::new());
    }
    let page = Page {
        path: path.to_owned(),
        content: repository.read(path)?,
    };
    read(&page).map_err(|reason| Problem::new(path, reason))
}
