//! All the files of a version from the programs of each platform.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::files::{Mode, Packed, empty, names, problem, read, sha256, write};
use super::licenses::{notices, without_marks};
use super::platforms::{PLATFORMS, PROGRAM, Platform, System};
use super::sheet::{Role, file, fixed, image_file, sheet};
use super::{PAPERS, Release, archive, comparison, components, image};
use crate::dependencies::{Delivered, Systems, delivered};
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

/// Where the compiler keeps the notices of its standard library, from its own folder.
const OF_THE_COMPILER: &str = "share/doc/rust/COPYRIGHT-library.html";
/// What the second builds gave. C6 does not name it, so it has no signature of its own: the checksums have its line.
pub(super) const SECOND_BUILDS: &str = "second-build.txt";
const OF_MUSL: &str = "packaging/licenses/musl.txt";

/// What all the platforms share.
struct Shared<'a> {
    repository: &'a Repository,
    release: &'a Release,
    /// The version of the compiler, and its folder.
    compiler: (String, PathBuf),
    work: PathBuf,
    to: &'a Path,
}

/// Writes in `to`, which it empties, every file of the version that C6 names, except the signatures. In `builds` there is
/// a folder for each platform, with its program. `work` is a folder that it empties too.
pub(super) fn assemble(
    repository: &Repository,
    release: &Release,
    builds: &Path,
    work: &Path,
    to: &Path,
) -> Result<(), Problem> {
    empty(to)?;
    let shared = Shared {
        repository,
        release,
        compiler: compiler(repository)?,
        work: empty(work)?,
        to,
    };
    let mut files = Vec::new();
    let mut second_builds = Vec::new();
    for platform in &PLATFORMS {
        let build = builds.join(platform.name);
        files.extend(shared.platform(platform, &build.join(platform.program()))?);
        second_builds.extend(read(&build.join(comparison::FILE))?);
    }
    let version = &release.version;
    write(
        &to.join(format!("{PROGRAM}-{version}-{SECOND_BUILDS}")),
        second_builds,
    )?;
    let sheet = sheet(fixed(repository)?, release, files)?;
    write(&to.join(super::sheet::name(version)), text(&sheet)?)?;
    let sums = sums(to)?;
    write(
        &to.join(format!("{PROGRAM}-{version}-sha256sums.txt")),
        sums,
    )
}

impl Shared<'_> {
    /// The files of a platform, as the sheet says them.
    fn platform(
        &self,
        platform: &Platform,
        program: &Path,
    ) -> Result<Vec<serde_json::Value>, Problem> {
        let version = &self.release.version;
        let libraries = delivered(self.repository, Systems::Only(platform.target))?;
        let packed = self.packed(platform, program, &libraries)?;
        let archive = self.to.join(platform.archive(version));
        let instant = self.release.instant;
        archive::pack(platform, &packed, instant, &self.work, &archive)?;
        let list = components::components(self.release, platform, &self.compiler.0, &libraries);
        let components = self.to.join(platform.components(version));
        write(&components, text(&list)?)?;
        let mut files = vec![
            file(Role::Archive, platform, &archive)?,
            file(Role::Components, platform, &components)?,
        ];
        if let System::Linux(architecture) = platform.system {
            let image = self.to.join(platform.image(version));
            let digest =
                image::write_image(self.release, architecture, &packed, &self.work, &image)?;
            files.push(image_file(platform, &image, &digest)?);
        }
        Ok(files)
    }

    fn packed(
        &self,
        platform: &Platform,
        program: &Path,
        libraries: &[Delivered],
    ) -> Result<Vec<Packed>, Problem> {
        let root = self.repository.root();
        let of_rust = self.compiler.1.join(OF_THE_COMPILER);
        let of_rust = String::from_utf8_lossy(&read(&of_rust)?).into_owned();
        let of_rust = without_marks(&of_rust);
        let mut others = vec![("The standard library of Rust", of_rust)];
        if let System::Linux(_) = platform.system {
            others.push(("musl", self.repository.read(OF_MUSL)?));
        }
        let notices = notices(&self.repository.read("NOTICES")?, libraries, &others)?;
        let [license, list] = PAPERS;
        let mut files = vec![
            Packed {
                path: platform.program(),
                content: read(program)?,
                mode: Mode::Run,
            },
            Packed::read(license, &root.join(license))?,
            Packed {
                path: list.to_owned(),
                content: notices.into_bytes(),
                mode: Mode::Read,
            },
        ];
        let of_system = match platform.system {
            System::Linux(_) => Some("nucifraga.service"),
            System::Macos => Some("nucifraga.plist"),
            System::Windows => None,
        };
        if let Some(name) = of_system {
            files.push(Packed::read(name, &root.join("packaging").join(name))?);
        }
        Ok(files)
    }
}

/// The files of a version that need a signature: all those that C6 names.
pub(super) fn signed(folder: &Path) -> Result<Vec<String>, Problem> {
    let mut names = names(folder)?;
    names.retain(|name| !name.ends_with(SECOND_BUILDS));
    Ok(names)
}

/// The version of the compiler and its folder.
fn compiler(repository: &Repository) -> Result<(String, PathBuf), Problem> {
    let ask = |words: &[&str]| {
        let mut rustc = Command::new("rustc");
        process::read(rustc.current_dir(repository.root()).args(words))
    };
    let version = ask(&["--version"])?;
    let version = version.split_whitespace().nth(1).unwrap_or_default();
    let folder = ask(&["--print", "sysroot"])?;
    Ok((version.to_owned(), PathBuf::from(folder.trim())))
}

/// The lines of `sha256sum` for every file of the folder, in the order of their names.
fn sums(folder: &Path) -> Result<String, Problem> {
    let lines = names(folder)?.into_iter().map(|name| {
        let digest = sha256(&folder.join(&name))?;
        Ok(format!("{digest}  {name}\n"))
    });
    lines.collect()
}

fn text(content: &serde_json::Value) -> Result<String, Problem> {
    let text = serde_json::to_string_pretty(content)
        .map_err(|error| problem(Path::new("what is written in JSON"), error))?;
    Ok(format!("{text}\n"))
}
