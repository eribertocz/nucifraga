//! A version is sent once and in one order (CIN-2): the image, the files, and last the release sheet, without which a release is
//! not a version. Nothing that is there is replaced.

use std::path::Path;
use std::process::Command;

use super::conditions::check_page;
use super::files::names;
use super::{Release, sheet};
use crate::checks::Context;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;

/// Sends the files of `folder`, and the image of `images`, to the release that the maintainer created. What it gives has to be
/// corrected, and then nothing was sent.
pub(super) fn send(
    context: &Context,
    release: &Release,
    folder: &Path,
    images: &Path,
) -> Result<Vec<Finding>, Problem> {
    let tag = format!("v{}", release.version);
    let findings = check_page(context, &tag)?;
    if !findings.is_empty() {
        return Ok(findings);
    }
    let files = in_order(names(folder)?, &release.version)?;
    let slug = context.slug()?;
    each(&files, |sent| match sent {
        Sent::Image => {
            let mut skopeo = Command::new("skopeo");
            skopeo.args(["copy", "--all", "--preserve-digests"]);
            skopeo.arg(format!("oci:{}:{}", images.display(), release.version));
            process::read(skopeo.arg(format!("docker://{}", release.image()))).map(drop)
        }
        Sent::File(name) => {
            let mut upload = Command::new("gh");
            upload.args(["release", "upload", &tag, "--repo", &slug]);
            process::read(upload.arg(folder.join(name))).map(drop)
        }
    })?;
    Ok(findings)
}

/// What is sent at once.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Sent<'a> {
    Image,
    File(&'a str),
}

/// The signature of the sheet and the sheet go last. It fails if one of the two is not there.
fn in_order(mut files: Vec<String>, version: &str) -> Result<Vec<String>, Problem> {
    let sheet = sheet::name(version);
    for last in [format!("{sheet}.sigstore.json"), sheet] {
        let place = files.iter().position(|file| *file == last);
        let place = place.ok_or_else(|| Problem::new(&last, "it is not among the files"))?;
        let file = files.remove(place);
        files.push(file);
    }
    Ok(files)
}

/// Sends one thing after another, and stops at the first that fails, saying what is already there.
fn each(
    files: &[String],
    mut send: impl FnMut(Sent<'_>) -> Result<(), Problem>,
) -> Result<(), Problem> {
    let mut there = Vec::new();
    let everything = std::iter::once(Sent::Image).chain(files.iter().map(|file| Sent::File(file)));
    for one in everything {
        let name = match one {
            Sent::Image => "the image",
            Sent::File(name) => name,
        };
        send(one).map_err(|problem| {
            let there = if there.is_empty() {
                "nothing".to_owned()
            } else {
                there.join(", ")
            };
            let reason = format!(
                "{problem}\nIt was cut here, and this one may be there or not. Already there: {there}.\n\
                 This version is not complete and its number is not used again (CIN-2.1)"
            );
            Problem::new(name, reason)
        })?;
        there.push(name);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
