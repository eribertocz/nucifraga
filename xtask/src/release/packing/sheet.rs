//! The release sheet of a version: what is fixed, with the version and its files (DEL-4.6).

use std::path::Path;

use serde_json::{Value, json};

use super::image;
use super::tools::sha256;
use crate::problem::Problem;
use crate::release::Release;
use crate::release::files::size;
use crate::release::platforms::{PLATFORMS, Platform};
use crate::release::sheet::{FIXED, WORKFLOW};

/// `files` are the ones of [`file`] and [`image_file`]. It fails if what is fixed has no place for what changes.
pub(super) fn sheet(fixed: Value, release: &Release, files: Vec<Value>) -> Result<Value, Problem> {
    let Release {
        version,
        commit,
        repository,
        ..
    } = release;
    let mut sheet = fixed;
    let page = format!("{repository}/blob/v{version}/spec/reference/configuration.md");
    put(&mut sheet, "/configuration", "reference", page.into())?;
    let source = json!({
        "repository": repository,
        "tag": format!("v{version}"),
        "commit": commit,
        "release_workflow": WORKFLOW,
    });
    let platforms = PLATFORMS.iter().map(|platform| platform.name).collect();
    let advisories = format!("{repository}/security/advisories").into();
    for (key, value) in [
        ("version", json!(version)),
        ("source", source),
        ("platforms", platforms),
        ("files", files.into()),
        ("advisories", advisories),
    ] {
        put(&mut sheet, "", key, value)?;
    }
    Ok(sheet)
}

/// Writes a key in an object of the sheet.
fn put(sheet: &mut Value, object: &str, key: &str, value: Value) -> Result<(), Problem> {
    let object = sheet.pointer_mut(object).and_then(Value::as_object_mut);
    let object =
        object.ok_or_else(|| Problem::new(FIXED, format!("there is no place for `{key}`")))?;
    object.insert(key.to_owned(), value);
    Ok(())
}

/// What a file is, as the sheet says it.
#[derive(Clone, Copy, Debug)]
pub(super) enum Role {
    Archive,
    Components,
}

pub(super) fn file(role: Role, platform: &Platform, path: &Path) -> Result<Value, Problem> {
    let role = match role {
        Role::Archive => "archive",
        Role::Components => "bill_of_materials",
    };
    described(role, platform, path)
}

/// `digest` is that of the manifest of the image.
pub(super) fn image_file(platform: &Platform, path: &Path, digest: &str) -> Result<Value, Problem> {
    let mut file = described("image", platform, path)?;
    for (key, value) in [
        ("image_digest", digest),
        ("program_path", image::PROGRAM_PATH),
        ("user", image::USER),
    ] {
        put(&mut file, "", key, value.into())?;
    }
    Ok(file)
}

fn described(role: &str, platform: &Platform, path: &Path) -> Result<Value, Problem> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    Ok(json!({
        "name": name,
        "role": role,
        "platform": platform.name,
        "sha256": sha256(path)?,
        "size": size(path)?,
    }))
}
