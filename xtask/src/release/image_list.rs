//! The images of all the processors under one name, as the registry receives them (CIN-2). Each one keeps its bytes, so its
//! digest is that of the sheet.

use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use super::Release;
use super::files::{empty, problem, read, write};
use super::image::{INDEX, blobs, finish, keep};
use super::platforms::{PLATFORMS, System};
use crate::problem::Problem;
use crate::process;

/// Joins the images of a version in the folder `to`, which it empties.
pub(super) fn join(release: &Release, from: &Path, to: &Path) -> Result<(), Problem> {
    empty(to)?;
    let blobs = blobs(to)?;
    let mut manifests = Vec::new();
    for platform in &PLATFORMS {
        if let System::Linux(_) = platform.system {
            let image = from.join(platform.image(&release.version));
            let mut unpack = Command::new("tar");
            unpack.arg("--extract").arg("--file").arg(&image);
            process::read(unpack.arg("--directory").arg(to))?;
            manifests.push(manifest(&to.join("index.json"))?);
        }
    }
    let list = json!({ "schemaVersion": 2, "mediaType": INDEX, "manifests": manifests });
    let written = to.join("list.json");
    write(&written, list.to_string())?;
    let list = keep(&blobs, &written)?;
    let listed = json!({
        "mediaType": INDEX,
        "digest": list.digest,
        "size": list.size,
        "annotations": { "org.opencontainers.image.ref.name": release.version },
    });
    finish(to, listed)
}

/// The only image of an index, without the names that it had alone.
fn manifest(index: &Path) -> Result<Value, Problem> {
    let content: Value =
        serde_json::from_slice(&read(index)?).map_err(|error| problem(index, error))?;
    let manifest = content.pointer("/manifests/0").and_then(Value::as_object);
    let mut manifest = manifest
        .ok_or_else(|| problem(index, "it has no image"))?
        .clone();
    manifest.remove("annotations");
    Ok(manifest.into())
}
