//! The release sheet: what `ornis` reads to install a version (DEL-4.6). What does not change from one version to the next
//! is in `packaging/sheet.json`; `packing` adds the version and its files.

use serde_json::Value;

use super::platforms::PROGRAM;
use crate::problem::Problem;
use crate::repository::Repository;

pub(super) const FIXED: &str = "packaging/sheet.json";
/// The workflow that signs. C6 only accepts what was signed by the one that the sheet names.
pub(super) const WORKFLOW: &str = ".github/workflows/release.yml";

pub(super) fn name(version: &str) -> String {
    format!("{PROGRAM}-{version}-release.json")
}

/// What does not change from one version to the next.
pub(super) fn fixed(repository: &Repository) -> Result<Value, Problem> {
    serde_json::from_str(&repository.read(FIXED)?).map_err(|error| Problem::new(FIXED, error))
}

/// What a path of the sheet, as `/backup/method`, has. Nothing is `null`.
pub(super) fn at<'a>(sheet: &'a Value, path: &str) -> &'a Value {
    sheet.pointer(path).unwrap_or(&Value::Null)
}
