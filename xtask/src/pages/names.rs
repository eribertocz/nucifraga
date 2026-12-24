//! The names of the files (CIN-1.4): every tool of every system reads them the same way.

use crate::finding::Finding;

pub(crate) fn check_names(files: &[String]) -> Vec<Finding> {
    let simple = |one: char| one.is_ascii_alphanumeric() || "._-/".contains(one);
    let strange = files.iter().filter(|path| !path.chars().all(simple));
    let reason = "a name of a file has only letters without accents, digits, `.`, `_` and `-`";
    strange
        .map(|path| Finding::new("CIN-1.4", path.escape_debug().to_string(), reason))
        .collect()
}
