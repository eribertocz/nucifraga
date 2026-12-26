//! The program of a platform, without anything that depends on the computer that builds it (THR-4.6).

use std::fs;
use std::path::Path;

use super::files::{empty, problem};
use super::platforms::{PROGRAM, Platform, System};
use crate::checks::Context;
use crate::problem::Problem;
use crate::process;

/// What separates the flags in the variable of Cargo that admits spaces inside them.
const SEPARATOR: &str = "\u{1f}";
/// The oldest macOS that C6 asks for.
const MACOS: &str = "14.0";

/// Builds it and leaves it in `to`, which it empties.
pub(super) fn build(context: &Context, platform: &Platform, to: &Path) -> Result<(), Problem> {
    let root = context.repository.root();
    let mut cargo = process::cargo(root);
    cargo
        .args(["build", "--release", "--locked", "--package", PROGRAM])
        .args(["--target", platform.target])
        .env(
            "CARGO_ENCODED_RUSTFLAGS",
            flags(platform, root, &context.cargo_home).join(SEPARATOR),
        );
    if platform.system == System::Macos {
        cargo.env("MACOSX_DEPLOYMENT_TARGET", MACOS);
    }
    process::read(&mut cargo)?;
    let built = root.join("target").join(platform.target).join("release");
    let built = built.join(platform.program());
    let place = empty(to)?.join(platform.program());
    fs::copy(&built, &place)
        .map(drop)
        .map_err(|error| problem(&built, error))
}

/// The folders of this computer are written in the program with other names. On Windows, what it needs of the system goes
/// inside, because an empty one does not have it, and the linker writes no date.
fn flags(platform: &Platform, root: &Path, cargo_home: &Path) -> Vec<String> {
    let mut flags = vec![
        format!("--remap-path-prefix={}=/nucifraga", root.display()),
        format!("--remap-path-prefix={}=/cargo", cargo_home.display()),
    ];
    if platform.system == System::Windows {
        flags.push("-Ctarget-feature=+crt-static".to_owned());
        flags.push("-Clink-arg=/Brepro".to_owned());
    }
    flags
}
