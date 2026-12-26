//! The image, started as whoever installs it: without a network, without writing in it and with nothing else inside
//! (DEL-1.3, TEC-1.1).

use std::path::Path;
use std::process::Command;

use super::names;
use crate::problem::Problem;
use crate::process;
use crate::release::Release;
use crate::release::platforms::{PROGRAM, Platform};

/// Loads the image of this computer and starts it. It fails if the program does not work alone, or if there is a shell.
pub(super) fn try_image(release: &Release, folder: &Path) -> Result<(), Problem> {
    let image = release.image();
    let file = folder.join(names::image(Platform::here()?, &release.version));
    process::read(Command::new("docker").args(["load", "--input"]).arg(file))?;
    let said = process::read(run().arg(&image).arg("version"))?;
    if said.trim() != format!("{PROGRAM} {}", release.version) {
        return Err(Problem::new(image, format!("it says `{}`", said.trim())));
    }
    // Its user may write in the place of its storage, which is a new volume here.
    process::read(
        run()
            .arg(&image)
            .args(["keys", "new", "/var/lib/nucifraga/keys"]),
    )?;
    let shell = process::run(run().args(["--entrypoint", "/bin/sh", &image, "-c", "exit 0"]))?;
    if shell.success {
        return Err(Problem::new(image, "it has a shell"));
    }
    Ok(())
}

fn run() -> Command {
    let mut run = Command::new("docker");
    run.args(["run", "--rm", "--network=none", "--read-only"]);
    run
}
