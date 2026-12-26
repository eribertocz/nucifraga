//! The names of the files of a version, as C6 gives them (DEL-1.1).

use crate::release::platforms::{PROGRAM, Platform, System};

pub(super) fn archive(platform: &Platform, version: &str) -> String {
    match platform.system {
        System::Windows => file(platform, version, "zip"),
        System::Linux | System::Macos => file(platform, version, "tar.gz"),
    }
}

pub(super) fn components(platform: &Platform, version: &str) -> String {
    file(platform, version, "cdx.json")
}

pub(super) fn image(platform: &Platform, version: &str) -> String {
    file(platform, version, "oci.tar")
}

fn file(platform: &Platform, version: &str, ending: &str) -> String {
    format!("{PROGRAM}-{version}-{}.{ending}", platform.name)
}
