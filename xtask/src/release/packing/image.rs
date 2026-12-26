//! The image of a Linux: the program, what its licences ask to go with it, and the folder of its storage. There is no
//! system in it, so no shell either (DEL-1.3). It is written here and not by a builder of images, so that its bytes are
//! always the same.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::tools::{Mode, Packed, gzip, lay_out, sha256, tar};
use crate::problem::Problem;
use crate::process;
use crate::release::Release;
use crate::release::files::{empty, names, problem, size, write};
use crate::release::platforms::{PROGRAM, Platform};

/// Where the program is.
pub(super) const PROGRAM_PATH: &str = "/usr/local/bin/nucifraga";
/// Who runs it. The number belongs to nobody in any system.
pub(super) const USER: &str = "65532:65532";
const OWNER: &str = "65532";
/// The folder for the storage, already of that user: a new volume takes its owner from it.
const STORAGE: &str = "var/lib/nucifraga";
/// Where the licences go.
const PAPERS: &str = "usr/share/doc/nucifraga";
/// The port of the service if the configuration does not say another.
const PORT: &str = "47403/tcp";

const MANIFEST: &str = "application/vnd.oci.image.manifest.v1+json";
pub(super) const INDEX: &str = "application/vnd.oci.image.index.v1+json";
const CONFIGURATION: &str = "application/vnd.oci.image.config.v1+json";
const LAYER: &str = "application/vnd.oci.image.layer.v1.tar+gzip";

/// Writes the image of a Linux in `to`, and gives the digest of its manifest. `program` and `papers` are the files of the archive.
/// `work` is a folder that it may empty.
pub(super) fn write_image(
    release: &Release,
    instant: u64,
    platform: &Platform,
    archive: &[Packed],
    work: &Path,
    to: &Path,
) -> Result<String, Problem> {
    // The names that the images give to the processors.
    let architecture = match platform.name {
        "linux-arm64" => "arm64",
        _ => "amd64",
    };
    let layout = empty(&work.join("image"))?;
    let blobs = blobs(&layout)?;
    let tree = work.join("layer.tar");
    layer(archive, instant, work, &tree)?;
    let uncompressed = sha256(&tree)?;
    let layer = keep(&blobs, &gzip(&tree)?)?;
    let configuration = configuration(release, architecture, &uncompressed);
    let configuration = keep_json(&blobs, work, &configuration)?;
    let manifest = json!({
        "schemaVersion": 2,
        "mediaType": MANIFEST,
        "config": configuration.named(CONFIGURATION),
        "layers": [layer.named(LAYER)],
    });
    let manifest = keep_json(&blobs, work, &manifest)?;
    let listed = json!({
        "mediaType": MANIFEST,
        "digest": manifest.digest,
        "size": manifest.size,
        "platform": { "architecture": architecture, "os": "linux" },
        // The first is its tag in any tool; the second, the whole name that `docker load` gives it, which has to say its
        // registry.
        "annotations": {
            "org.opencontainers.image.ref.name": release.version,
            "io.containerd.image.name": release.image(),
        },
    });
    finish(&layout, listed)?;
    let kept = names(&blobs)?;
    let kept = kept.iter().map(|name| format!("blobs/sha256/{name}"));
    let mut pack = tar(&layout, instant, "0");
    pack.arg("--mode=u=rwX,go=rX").arg("--create").arg("--file");
    pack.arg(to).args(["oci-layout", "index.json"]).args(kept);
    process::read(&mut pack)?;
    Ok(manifest.digest)
}

/// The folder of the pieces of an image, which it makes.
pub(super) fn blobs(layout: &Path) -> Result<PathBuf, Problem> {
    let blobs = layout.join("blobs").join("sha256");
    fs::create_dir_all(&blobs).map_err(|error| problem(&blobs, error))?;
    Ok(blobs)
}

/// Writes in a layout the only image that it has.
pub(super) fn finish(layout: &Path, listed: Value) -> Result<(), Problem> {
    let index = json!({ "schemaVersion": 2, "mediaType": INDEX, "manifests": [listed] });
    write(&layout.join("index.json"), index.to_string())?;
    let version = json!({ "imageLayoutVersion": "1.0.0" });
    write(&layout.join("oci-layout"), version.to_string())
}

/// The only layer. Every folder has its own entry, so that none depends on who unpacks it.
fn layer(archive: &[Packed], instant: u64, work: &Path, to: &Path) -> Result<(), Problem> {
    let files: Vec<Packed> = archive.iter().filter_map(inside).collect();
    let laid = work.join("layer");
    lay_out(&laid, &files, instant)?;
    let storage = laid.join(STORAGE);
    fs::create_dir_all(&storage).map_err(|error| problem(&storage, error))?;
    let folders = [
        "usr",
        "usr/local",
        "usr/local/bin",
        "usr/share",
        "usr/share/doc",
        PAPERS,
        "var",
        "var/lib",
    ];
    let mut of_nobody = tar(&laid, instant, "0");
    of_nobody
        .args(["--mode=u=rwX,go=rX", "--create", "--file"])
        .arg(to)
        .args(folders)
        .args(files.iter().map(|file| &file.path));
    process::read(&mut of_nobody)?;
    let mut of_user = tar(&laid, instant, OWNER);
    of_user
        .args(["--mode=0700", "--append", "--file"])
        .arg(to)
        .arg(STORAGE);
    process::read(&mut of_user).map(drop)
}

/// Where a file of the archive goes in the image. What only helps to start it in a system without images stays out.
fn inside(file: &Packed) -> Option<Packed> {
    let path = match (file.mode, file.path.as_str()) {
        (Mode::Run, _) => PROGRAM_PATH.trim_start_matches('/').to_owned(),
        (Mode::Read, name) if super::PAPERS.contains(&name) => format!("{PAPERS}/{name}"),
        (Mode::Read, _) => return None,
    };
    Some(Packed {
        path,
        content: file.content.clone(),
        mode: file.mode,
    })
}

fn configuration(release: &Release, architecture: &str, layer: &str) -> Value {
    json!({
        "architecture": architecture,
        "os": "linux",
        "config": {
            "User": USER,
            "Entrypoint": [PROGRAM_PATH],
            "WorkingDir": "/",
            "ExposedPorts": { PORT: {} },
            "Volumes": { format!("/{STORAGE}"): {} },
            "Labels": {
                "org.opencontainers.image.title": PROGRAM,
                "org.opencontainers.image.version": release.version,
                "org.opencontainers.image.revision": release.commit,
                "org.opencontainers.image.source": release.repository,
                "org.opencontainers.image.licenses": "Apache-2.0",
            },
        },
        "rootfs": { "type": "layers", "diff_ids": [format!("sha256:{layer}")] },
    })
}

/// A piece of the image, by its content.
pub(super) struct Blob {
    pub(super) digest: String,
    pub(super) size: u64,
}

impl Blob {
    /// As another piece names it.
    fn named(&self, media: &str) -> Value {
        json!({ "mediaType": media, "digest": self.digest, "size": self.size })
    }
}

fn keep_json(blobs: &Path, work: &Path, content: &Value) -> Result<Blob, Problem> {
    let written = work.join("blob.json");
    write(&written, content.to_string())?;
    keep(blobs, &written)
}

/// Moves a file to the place that its digest says.
pub(super) fn keep(blobs: &Path, file: &Path) -> Result<Blob, Problem> {
    let (digest, size) = (sha256(file)?, size(file)?);
    let place = blobs.join(&digest);
    fs::rename(file, &place).map_err(|error| problem(&place, error))?;
    Ok(Blob {
        digest: format!("sha256:{digest}"),
        size,
    })
}

#[cfg(test)]
mod tests {
    use super::{Mode, Packed, inside};

    #[test]
    fn del_1_3_only_the_program_and_its_papers_go_in_the_image() {
        let files = [
            ("nucifraga", Mode::Run),
            ("LICENSE", Mode::Read),
            ("NOTICES", Mode::Read),
            ("nucifraga.service", Mode::Read),
        ];
        let files = files.map(|(path, mode)| Packed {
            path: path.to_owned(),
            content: path.as_bytes().to_vec(),
            mode,
        });
        let inside: Vec<(String, Mode)> = files
            .iter()
            .filter_map(inside)
            .map(|file| (file.path, file.mode))
            .collect();
        let expected = [
            ("usr/local/bin/nucifraga", Mode::Run),
            ("usr/share/doc/nucifraga/LICENSE", Mode::Read),
            ("usr/share/doc/nucifraga/NOTICES", Mode::Read),
        ];
        assert_eq!(inside, expected.map(|(path, mode)| (path.to_owned(), mode)));
        let user = super::USER.split(':');
        assert!(user.clone().count() == 2 && user.clone().all(|one| one != "0"));
    }
}
