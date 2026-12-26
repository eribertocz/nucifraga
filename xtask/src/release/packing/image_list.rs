//! The images of all the processors under one name, as the registry receives them (CIN-2). Each one keeps its bytes, so its
//! digest is that of the sheet.

use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};

use super::image::{INDEX, blobs, finish, keep};
use super::names;
use crate::problem::Problem;
use crate::process;
use crate::release::files::{empty, problem, read, write};
use crate::release::image_list::manifest;
use crate::release::platforms::{PLATFORMS, System};
use crate::release::{Release, sheet};

/// Joins the images of a version in the folder `to`, which it empties.
pub(super) fn join(release: &Release, from: &Path, to: &Path) -> Result<(), Problem> {
    empty(to)?;
    let blobs = blobs(to)?;
    let mut manifests = Vec::new();
    for platform in &PLATFORMS {
        if let System::Linux = platform.system {
            let image = from.join(names::image(platform, &release.version));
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
