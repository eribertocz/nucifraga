//! The image, started as whoever installs it: without a network, without writing in it and with nothing else inside
//! (DEL-1.3, TEC-1.1).

use std::path::Path;
use std::process::Command;

use super::names;
use super::tools::unpack;
use crate::problem::Problem;
use crate::process;
use crate::release::Release;
use crate::release::files::empty;
use crate::release::platforms::{PROGRAM, Platform};

/// Gives the image of this computer to Docker and starts it. It fails if the program does not work alone, or if there is a shell.
pub(super) fn try_image(release: &Release, folder: &Path, work: &Path) -> Result<(), Problem> {
    let image = release.image();
    let file = folder.join(names::image(Platform::here()?, &release.version));
    unpack(&file, &empty(work)?)?;
    process::read(&mut brings(release, work))?;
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

/// Gives the image that is unpacked in a folder to Docker, whatever the storage of its images.
fn brings(release: &Release, folder: &Path) -> Command {
    let mut skopeo = Command::new("skopeo");
    skopeo.arg("copy");
    skopeo.arg(format!("oci:{}:{}", folder.display(), release.version));
    skopeo.arg(format!("docker-daemon:{}", release.image()));
    skopeo
}

fn run() -> Command {
    let mut run = Command::new("docker");
    run.args(["run", "--rm", "--network=none", "--read-only"]);
    run
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::brings;
    use crate::release::Release;

    /// `docker load` does not read our file where the images are kept in the classic storage: it asks for a `manifest.json`,
    /// which C6 does not admit. And `skopeo` does not unpack it by itself without being the administrator.
    #[test]
    fn del_1_3_the_image_reaches_any_docker_from_a_folder_that_is_ours() {
        let release = Release {
            version: "0.1.0".to_owned(),
            commit: String::new(),
            repository: "https://github.com/a/b".to_owned(),
        };
        let order = brings(&release, Path::new("unpacked"));
        assert_eq!(order.get_program(), "skopeo");
        let words: Vec<_> = order.get_args().collect();
        let expected = [
            "copy",
            "oci:unpacked:0.1.0",
            "docker-daemon:ghcr.io/a/b:0.1.0",
        ];
        assert_eq!(words, expected);
    }
}
