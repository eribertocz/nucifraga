//! Whether what is sent is what was made, and whether it arrived whole: names, sizes and SHA-256, against the checksums of the
//! version.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use super::comparison::SECOND_BUILDS;
use super::files::{names, problem, read, size};
use super::platforms::PROGRAM;
use super::registry::Run;
use crate::problem::Problem;

/// A file that is sent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct File {
    pub(super) name: String,
    size: u64,
    /// Its SHA-256.
    digest: String,
}

/// A file of a release, as the host says it.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct Asset {
    pub(super) name: String,
    size: u64,
    /// `uploaded`, when it arrived to its end.
    state: String,
    digest: Option<String>,
}

impl Asset {
    /// Whether it arrived to its end. An upload that fails may leave an empty file with its name.
    pub(super) fn is_whole(&self) -> bool {
        self.state == WHOLE && self.size > 0
    }
}

const WHOLE: &str = "uploaded";
pub(super) const SIGNATURE: &str = ".sigstore.json";

/// The files of a folder, in the order of their names. It fails if they are not those of its checksums, with their signatures.
pub(super) fn of_the_folder(
    folder: &Path,
    version: &str,
    run: Run<'_>,
) -> Result<Vec<File>, Problem> {
    let mut files = Vec::new();
    for name in names(folder)? {
        let path = folder.join(&name);
        let ended = run(Command::new("sha256sum").arg(&path))?;
        let digest = ended.output.split_whitespace().next().unwrap_or_default();
        if !ended.success || digest.is_empty() {
            return Err(problem(&path, ended.everything().trim()));
        }
        files.push(File {
            size: size(&path)?,
            digest: digest.to_owned(),
            name,
        });
    }
    check_sums(folder, &files, version)?;
    Ok(files)
}

/// Every file is in the checksums or is one of the signatures, every one of the checksums is there, and none lacks its
/// signature.
fn check_sums(folder: &Path, files: &[File], version: &str) -> Result<(), Problem> {
    let sums = format!("{PROGRAM}-{version}-sha256sums.txt");
    let content = String::from_utf8_lossy(&read(&folder.join(&sums))?).into_owned();
    let listed: BTreeMap<&str, &str> = content
        .lines()
        .filter_map(|line| line.split_once("  "))
        .map(|(digest, name)| (name, digest))
        .collect();
    let said = |name: &str| files.iter().find(|file| file.name == name);
    for (name, digest) in &listed {
        if said(name).is_none_or(|file| file.digest != *digest) {
            let reason = "it is not there as the checksums say: nothing is sent";
            return Err(Problem::new(*name, reason));
        }
    }
    for file in files {
        let signed = file.name.strip_suffix(SIGNATURE).unwrap_or(&file.name);
        if signed != sums && !listed.contains_key(signed) {
            let reason = "the checksums do not have it: nothing is sent";
            return Err(Problem::new(&file.name, reason));
        }
    }
    let unsigned = files.iter().find(|file| {
        let needs = !file.name.ends_with(SIGNATURE) && !file.name.ends_with(SECOND_BUILDS);
        needs && said(&format!("{}{SIGNATURE}", file.name)).is_none()
    });
    if let Some(file) = unsigned {
        return Err(Problem::new(
            &file.name,
            "it has no signature: nothing is sent",
        ));
    }
    Ok(())
}

/// The files of a version that need a signature: all those that C6 names.
pub(super) fn signed(folder: &Path) -> Result<Vec<String>, Problem> {
    let mut names = names(folder)?;
    names.retain(|name| !name.ends_with(SECOND_BUILDS));
    Ok(names)
}

/// What is different between what was sent and what the host has.
pub(super) fn compare(sent: &[File], there: &[Asset]) -> Vec<String> {
    let mut different = Vec::new();
    for file in sent {
        let Some(asset) = there.iter().find(|asset| asset.name == file.name) else {
            different.push(format!("{}: it did not arrive", file.name));
            continue;
        };
        let digest = asset.digest.as_deref().unwrap_or("none");
        if !asset.is_whole()
            || asset.size != file.size
            || digest != format!("sha256:{}", file.digest)
        {
            different.push(format!(
                "{}: it is not whole: {}, {} bytes of {}, {digest}",
                file.name, asset.state, asset.size, file.size
            ));
        }
    }
    let known = |asset: &&Asset| !sent.iter().any(|file| file.name == asset.name);
    let others = there.iter().filter(known);
    different.extend(others.map(|asset| format!("{}: nobody sent it", asset.name)));
    different
}

#[cfg(test)]
mod tests {
    use super::{Asset, File, compare};

    /// A file of 3 bytes, and what the host says of it.
    fn sent() -> (File, Asset) {
        let digest = "a".repeat(64);
        let asset = Asset {
            name: "a.zip".to_owned(),
            size: 3,
            state: "uploaded".to_owned(),
            digest: Some(format!("sha256:{digest}")),
        };
        let file = File {
            name: "a.zip".to_owned(),
            size: 3,
            digest,
        };
        (file, asset)
    }

    #[test]
    fn cin_2_1_a_file_arrived_only_if_it_is_whole_and_the_same() {
        let (file, asset) = sent();
        let files = [file];
        assert!(compare(&files, std::slice::from_ref(&asset)).is_empty());
        let others = [
            Asset {
                size: 0,
                ..asset.clone()
            },
            Asset {
                state: "starter".to_owned(),
                ..asset.clone()
            },
            Asset {
                digest: None,
                ..asset.clone()
            },
            Asset {
                digest: Some(format!("sha256:{}", "b".repeat(64))),
                ..asset.clone()
            },
        ];
        for other in others {
            let different = compare(&files, std::slice::from_ref(&other));
            assert!(
                different.len() == 1 && different[0].contains("not whole"),
                "{other:?}"
            );
        }
        assert_eq!(compare(&files, &[]), ["a.zip: it did not arrive"]);
        let more = Asset {
            name: "b.zip".to_owned(),
            ..asset.clone()
        };
        assert_eq!(compare(&files, &[asset, more]), ["b.zip: nobody sent it"]);
    }
}
