//! What an image in a folder has inside, as OCI writes it.

use std::path::Path;

use serde_json::Value;

use super::files::{problem, read};
use super::sheet;
use crate::problem::Problem;

/// The manifest of the only image of a folder, as it is sent.
pub(super) fn sent(images: &Path) -> Result<String, Problem> {
    let index = images.join("index.json");
    let listed = manifest(&index)?;
    let digest = sheet::at(&listed, "/digest").as_str().unwrap_or_default();
    let digest = digest.trim_start_matches("sha256:");
    let list = read(&images.join("blobs").join("sha256").join(digest))?;
    String::from_utf8(list).map_err(|error| problem(&index, error))
}

/// The only image of an index, without the names that it had alone.
pub(super) fn manifest(index: &Path) -> Result<Value, Problem> {
    let content: Value =
        serde_json::from_slice(&read(index)?).map_err(|error| problem(index, error))?;
    let manifest = content.pointer("/manifests/0").and_then(Value::as_object);
    let mut manifest = manifest
        .ok_or_else(|| problem(index, "it has no image"))?
        .clone();
    manifest.remove("annotations");
    Ok(manifest.into())
}
