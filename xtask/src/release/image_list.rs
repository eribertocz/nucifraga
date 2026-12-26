//! The images of all the processors under one name, as the registry receives them (CIN-2). Each one keeps its bytes, so its
//! digest is that of the sheet.

use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use super::Release;
use super::files::{empty, problem, read, write};
use super::image::{INDEX, blobs, finish, keep};
use super::platforms::{PLATFORMS, System};
use super::sheet;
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
    as_in_the_sheet(&manifests, &from.join(sheet::name(&release.version)))?;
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

/// The manifest of the only image of a folder, as it is sent.
pub(super) fn sent(images: &Path) -> Result<String, Problem> {
    let index = images.join("index.json");
    let listed = manifest(&index)?;
    let digest = sheet::at(&listed, "/digest").as_str().unwrap_or_default();
    let digest = digest.trim_start_matches("sha256:");
    let list = read(&images.join("blobs").join("sha256").join(digest))?;
    String::from_utf8(list).map_err(|error| problem(&index, error))
}

/// Whoever installs believes the sheet, so what is sent has the images that it says and no other.
fn as_in_the_sheet(manifests: &[Value], path: &Path) -> Result<(), Problem> {
    let sheet: Value =
        serde_json::from_slice(&read(path)?).map_err(|error| problem(path, error))?;
    let files = sheet::at(&sheet, "/files").as_array();
    let files = files.map_or(&[][..], Vec::as_slice).iter();
    let expected: Vec<&Value> = files.filter_map(|file| file.get("image_digest")).collect();
    let digests: Vec<&Value> = manifests
        .iter()
        .filter_map(|one| one.get("digest"))
        .collect();
    (expected == digests)
        .then_some(())
        .ok_or_else(|| problem(path, "it does not have the images that are sent"))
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
