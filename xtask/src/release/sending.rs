//! A version is sent once and in one order (CIN-2): the image, the files, and last the release sheet, without which a release is
//! not a version. Nothing that is there is replaced, and what is said of it is what the host and the registry answer.

use std::io::Write;
use std::path::Path;
use std::process::Command;

use super::arrived::{File, compare, of_the_folder};
use super::conditions::{check_page, page};
use super::registry::{Run, check_unused};
use super::{Release, sheet};
use crate::checks::Context;
use crate::finding::Finding;
use crate::problem::Problem;

/// How a version is sent, and where it goes.
struct Sending<'a> {
    context: &'a Context,
    release: &'a Release,
    tag: String,
    run: Run<'a>,
}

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
    findings.extend(check_unused(release, run)?);
    if !findings.is_empty() {
        return Ok(findings);
    }
    let files = in_order(of_the_folder(folder, &release.version, run)?, release)?;
    let mut sending = Sending {
        context,
        release,
        tag,
        run,
    };
    sending.image(images)?;
    tell(screen, "the image")?;
    let slug = context.slug()?;
    for (at, file) in files.iter().enumerate() {
        let before = files.get(..at).unwrap_or_default();
        let is_the_last = at.saturating_add(1) == files.len();
        if is_the_last {
            // Without it, it is not a version yet: everything else has to be there, and whole.
            sending.has(before)?;
        }
        let mut upload = Command::new("gh");
        upload.args(["release", "upload", &sending.tag, "--repo", &slug]);
        let ended = (sending.run)(upload.arg(folder.join(&file.name)))?;
        // The answer may be lost, and the sheet be there. What decides is whether everything is.
        if !ended.success && !(is_the_last && sending.has(&files).is_ok()) {
            return Err(sending.cut(&file.name, ended.everything().trim()));
        }
        tell(screen, &file.name)?;
    }
    sending.has(&files)?;
    Ok(findings)
}

impl Sending<'_> {
    fn image(&mut self, images: &Path) -> Result<(), Problem> {
        let mut skopeo = Command::new("skopeo");
        skopeo.args(["copy", "--all", "--preserve-digests"]);
        let version = &self.release.version;
        skopeo.arg(format!("oci:{}:{version}", images.display()));
        skopeo.arg(format!("docker://{}", self.release.image()));
        let ended = (self.run)(&mut skopeo)?;
        if !ended.success {
            return Err(self.cut("the image", ended.everything().trim()));
        }
        // The registry has to say it too.
        match check_unused(self.release, self.run) {
            Ok(Some(_)) => Ok(()),
            _ => Err(self.cut(
                "the image",
                "it was sent, and the registry does not say that it has it",
            )),
        }
    }

    /// Whether the release has these files and no other, whole.
    fn has(&mut self, files: &[File]) -> Result<(), Problem> {
        let there = page(self.context, &self.tag)?.assets;
        let different = compare(files, &there);
        if different.is_empty() {
            return Ok(());
        }
        Err(self.cut("the release", &different.join("\n")))
    }

    /// What is said when it is cut: the reason, what there is now, and whether the number can still be used.
    fn cut(&mut self, name: &str, reason: &str) -> Problem {
        let image = check_unused(self.release, self.run);
        let files = page(self.context, &self.tag).map(|page| page.assets);
        let now = match (&image, &files) {
            (Ok(None), Ok(files)) if files.is_empty() => {
                "Nothing was sent, neither the image nor a file: it can be run again".to_owned()
            }
            (Ok(image), Ok(files)) => {
                let mut there: Vec<&str> = files.iter().map(|file| file.name.as_str()).collect();
                if image.is_some() {
                    there.insert(0, "the image");
                }
                format!(
                    "It is not a version, and its number is not used again (CIN-2.1). There are: {}",
                    there.join(", ")
                )
            }
            _ => format!(
                "It is not known what there is. Look at whether the release {} has any file and whether {} exists: if there is \
                 something, its number is not used again (CIN-2.1); if there is nothing, it can be run again",
                self.tag,
                self.release.image()
            ),
        };
        Problem::new(name, format!("{reason}\n{now}"))
    }
}

/// The signature of the sheet and the sheet go last. It fails if one of the two is not there.
fn in_order(mut files: Vec<File>, release: &Release) -> Result<Vec<File>, Problem> {
    let sheet = sheet::name(&release.version);
    for last in [format!("{sheet}.sigstore.json"), sheet] {
        let place = files.iter().position(|file| file.name == last);
        let place = place.ok_or_else(|| Problem::new(&last, "it is not among the files"))?;
        let file = files.remove(place);
        files.push(file);
    }
    Ok(files)
}

fn tell(screen: &mut impl Write, sent: &str) -> Result<(), Problem> {
    writeln!(screen, "sent: {sent}")
        .and_then(|()| screen.flush())
        .map_err(|error| Problem::new("the screen", error))
}

#[cfg(test)]
mod tests;
