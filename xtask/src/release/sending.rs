//! A version is sent once and in one order (CIN-2): the image, the files, and last the release sheet, without which a release is
//! not a version. Nothing that is there is replaced, neither in the release nor in the registry.

use std::io::Write;
use std::path::Path;
use std::process::Command;

use super::conditions::check_page;
use super::files::names;
use super::registry::{Run, check_unused};
use super::{Release, sheet};
use crate::checks::Context;
use crate::finding::Finding;
use crate::problem::Problem;

/// Sends the files of `folder`, and the image of `images`, to the release that the maintainer created. What it gives has to be
/// corrected, and then nothing was sent. Each thing that arrives is told at once, because the job may be stopped at any moment.
pub(super) fn send(
    context: &Context,
    release: &Release,
    folder: &Path,
    images: &Path,
    run: Run<'_>,
    screen: &mut impl Write,
) -> Result<Vec<Finding>, Problem> {
    let tag = format!("v{}", release.version);
    let mut findings = check_page(context, &tag)?;
    findings.extend(check_unused(&release.image(), run)?);
    if !findings.is_empty() {
        return Ok(findings);
    }
    let sheet = sheet::name(&release.version);
    let files = in_order(names(folder)?, &sheet)?;
    let slug = context.slug()?;
    let mut skopeo = Command::new("skopeo");
    skopeo.args(["copy", "--all", "--preserve-digests"]);
    skopeo.arg(format!("oci:{}:{}", images.display(), release.version));
    skopeo.arg(format!("docker://{}", release.image()));
    let mut orders = vec![("the image".to_owned(), skopeo)];
    for file in files {
        let mut upload = Command::new("gh");
        upload.args(["release", "upload", &tag, "--repo", &slug]);
        upload.arg(folder.join(&file));
        orders.push((file, upload));
    }
    for (name, mut order) in orders {
        let ended = run(&mut order)?;
        if !ended.success {
            return Err(cut(&name, name == sheet, ended.everything().trim()));
        }
        writeln!(screen, "sent: {name}")
            .and_then(|()| screen.flush())
            .map_err(|error| Problem::new("the screen", error))?;
    }
    Ok(findings)
}

/// The signature of the sheet and the sheet go last. It fails if one of the two is not there.
fn in_order(mut files: Vec<String>, sheet: &str) -> Result<Vec<String>, Problem> {
    for last in [format!("{sheet}.sigstore.json"), sheet.to_owned()] {
        let place = files.iter().position(|file| *file == last);
        let place = place.ok_or_else(|| Problem::new(&last, "it is not among the files"))?;
        let file = files.remove(place);
        files.push(file);
    }
    Ok(files)
}

/// What is said when something fails halfway. It may have arrived all the same, and only its answer be lost.
fn cut(name: &str, is_the_last: bool, said: &str) -> Problem {
    let then = if is_the_last {
        "Look at whether it is in the release: if it is, the version is complete. If it is not, it is not a version, and its \
         number is not used again (CIN-2.1)"
    } else {
        "It was cut here: this one may be there or not, and what goes before it, written above, is. It is not a version, and \
         its number is not used again (CIN-2.1)"
    };
    Problem::new(name, format!("{said}\n{then}"))
}

#[cfg(test)]
mod tests;
