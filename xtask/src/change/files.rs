//! Which files a change may touch (FLU-3.3, CIN-1.4).

use super::{Branch, Issue};
use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;

const SCOPE: &str = ".github/specification-scope.txt";

/// What is specification: one path in each line, and a folder ends with `/`. It fails if the list is not there.
pub(crate) fn specification(repository: &Repository) -> Result<Vec<String>, Problem> {
    let list = repository.read(SCOPE)?;
    let places: Vec<String> = list
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    if places.is_empty() {
        return Err(Problem::new(SCOPE, "it is empty"));
    }
    Ok(places)
}

/// Whether a file is one of these places or is inside one.
pub(crate) fn within(path: &str, places: &[String]) -> bool {
    places.iter().any(|place| {
        if place.ends_with('/') {
            path.starts_with(place)
        } else {
            path == place
        }
    })
}

/// A branch of the specification changes only that, and one of an issue only the rest.
pub(crate) fn check_sides(
    files: &[String],
    branch: &Branch,
    specification: &[String],
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for file in files {
        let reason = match (branch, within(file, specification)) {
            (Branch::Specification, false) => {
                "it is not of the specification, and a `spec/` branch changes only that"
            }
            (Branch::Issue(_), true) => {
                "it is of the specification, and an `issue-` branch does not change it"
            }
            _ => continue,
        };
        findings.push(Finding::new("FLU-3.3", file, reason));
    }
    findings
}

/// Each file is in the section "Files" of its issue.
pub(crate) fn check_files(files: &[String], issue: &Issue) -> Vec<Finding> {
    let places = issue.files();
    let outside = files.iter().filter(|file| !within(file, &places));
    outside
        .map(|file| {
            Finding::new(
                "CIN-1.4",
                file,
                format!("it is not in \"Files\" of #{}", issue.number),
            )
        })
        .collect()
}

/// The folders whose files are of the program, whatever their form: a page in them may be a prompt.
const OF_THE_PROGRAM: [&str; 4] = ["contracts/", "crates/", "pieces/", "xtask/"];

/// What is only read by persons and by the checks of the specification, although it is not a page.
const ALSO_TEXT: [&str; 3] = ["LICENSE", "NOTICES", "coverage/assignment.json"];

/// Whether nothing has to be built: the change has only text (FLU-1.7).
pub(crate) fn only_text(files: &[String]) -> bool {
    files.iter().all(|file| {
        let page = file.ends_with(".md") || ALSO_TEXT.contains(&file.as_str());
        page && !OF_THE_PROGRAM.iter().any(|folder| file.starts_with(folder))
    })
}
