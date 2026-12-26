//! What is delivered with each version (DEL-1): how it is built, packed, looked at and tried before it is published.
//! Everything that `.github/workflows/release.yml` does and is not a call to the host is here, so that it can be run and
//! tried in any computer with Linux.

mod archive;
mod arrived;
mod assembly;
mod build;
mod checker;
mod comparison;
mod components;
mod conditions;
mod container;
mod files;
mod image;
mod image_list;
mod installation;
mod journey;
mod licenses;
mod platforms;
mod random;
mod registry;
mod sending;
mod sheet;

use std::io::Write;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;

use crate::checks::Context;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;
use checker::Signed;
use platforms::Platform;

/// What goes with every copy of the program: its licence, and the notices of what it has inside.
const PAPERS: [&str; 2] = ["LICENSE", "NOTICES"];

pub(crate) const HELP: &str = "\
cargo xtask release ready <tag>              whether this tag may be published
cargo xtask release registry                 what the registry says of the image of this version
cargo xtask release build <build>            builds the program of this system in a folder
cargo xtask release compare <build> <other>  whether both are the same program; written in the first
cargo xtask release try <build> <folder>     installs it, copies it, upgrades it and brings it back
cargo xtask release random <build> <folder> <minutes> <seed>  random input against its door
cargo xtask release assemble <builds> <release>  every file of the version, from the builds of all the systems
cargo xtask release contain <release>        starts the image of this system
cargo xtask release signed <release>         which files have a signature, for the CI
cargo xtask release images <release> <folder>  the images of all the processors under one name, to send them
cargo xtask release check <checker> <release> signed|unsigned  what the checker of C6 says
cargo xtask release send <release> <images>  sends it to the release of its tag, once";

/// The version that is delivered.
struct Release {
    version: String,
    commit: String,
    /// The instant of the commit, in seconds. Everything that is packed has it, so that packing twice gives the same.
    instant: u64,
    /// Its address.
    repository: String,
}

#[derive(Deserialize)]
struct Manifest {
    workspace: Workspace,
}

#[derive(Deserialize)]
struct Workspace {
    package: Package,
}

#[derive(Deserialize)]
struct Package {
    version: String,
    repository: String,
}

impl Release {
    fn read(repository: &Repository) -> Result<Self, Problem> {
        let manifest: Manifest = repository.read_toml("Cargo.toml")?;
        let Package {
            version,
            repository: address,
        } = manifest.workspace.package;
        let commit = process::read(&mut repository.git(["rev-parse", "HEAD"]))?;
        let instant = process::read(&mut repository.git(["show", "-s", "--format=%ct", "HEAD"]))?;
        let instant = instant.trim().parse();
        Ok(Self {
            version,
            commit: commit.trim().to_owned(),
            instant: instant.map_err(|error| Problem::new("the instant of the commit", error))?,
            repository: address,
        })
    }

    /// The whole name of its image: the registry of the host, the repository and the version.
    fn image(&self) -> String {
        let path = self.repository.trim_start_matches("https://github.com/");
        format!("ghcr.io/{path}:{}", self.version)
    }
}

/// Runs one of the commands of [`HELP`], and gives what has to be corrected before publishing.
pub(crate) fn run(
    words: &[&str],
    context: &Context,
    screen: &mut impl Write,
) -> Result<Vec<Finding>, Problem> {
    let repository = &context.repository;
    match words {
        ["ready", tag] => conditions::check_conditions(
            context,
            &Release::read(repository)?,
            tag,
            &mut process::run,
        ),
        ["check", checker, folder, signed @ ("signed" | "unsigned")] => {
            let signed = match *signed {
                "signed" => Signed::Yes,
                _ => Signed::NotYet,
            };
            let report = repository.root().join("target").join("release-report.json");
            checker::check(Path::new(checker), Path::new(folder), &report, signed)
        }
        ["send", folder, images] => {
            let release = Release::read(repository)?;
            let (folder, images) = (Path::new(folder), Path::new(images));
            sending::send(context, &release, folder, images, &mut process::run, screen)
        }
        ["registry"] => {
            // Only to see how it answers before there is a tag: a rehearsal stops for nothing of this.
            let release = Release::read(repository)?;
            let said = match registry::check_unused(&release, &mut process::run) {
                Ok(None) => format!("{}: it does not exist", release.image()),
                Ok(Some(finding)) => finding.to_string(),
                Err(problem) => problem.to_string(),
            };
            writeln!(screen, "{said}")
                .map(nothing)
                .map_err(|error| Problem::new("the screen", error))
        }
        _ => with_the_files(words, context, screen).map(nothing),
    }
}

/// The commands that make the files of the version, or look at them.
fn with_the_files(
    words: &[&str],
    context: &Context,
    screen: &mut impl Write,
) -> Result<(), Problem> {
    let repository = &context.repository;
    match words {
        ["assemble", builds, folder] => {
            let work = repository.root().join("target").join("release-work");
            let (builds, folder) = (Path::new(builds), Path::new(folder));
            let release = Release::read(repository)?;
            assembly::assemble(repository, &release, builds, &work, folder)
        }
        ["signed", folder] => {
            let names = assembly::signed(Path::new(folder))?;
            let names = serde_json::json!(names);
            writeln!(screen, "files={names}").map_err(|error| Problem::new("the screen", error))
        }
        ["images", folder, to] => {
            let release = Release::read(repository)?;
            image_list::join(&release, Path::new(folder), Path::new(to))
        }
        ["contain", folder] => container::try_image(&Release::read(repository)?, Path::new(folder)),
        _ => with_a_build(words, context, screen),
    }
}

/// The commands about the program of this system, which is in a folder.
fn with_a_build(words: &[&str], context: &Context, screen: &mut impl Write) -> Result<(), Problem> {
    let platform = Platform::here()?;
    let program = |folder: &str| Path::new(folder).join(platform.program());
    let sheet = || sheet::fixed(&context.repository);
    match words {
        ["build", folder] => build::build(context, platform, Path::new(folder)),
        ["compare", first, second] => {
            let first = Path::new(first);
            let line = comparison::compare(platform, first, Path::new(second))?;
            files::write(&first.join(comparison::FILE), line)
        }
        ["try", folder, place] => {
            let program = program(folder);
            journey::travel(Path::new(place), sheet()?, &program, &program)
        }
        ["random", folder, place, minutes, seed] => {
            let lasts = Duration::from_secs(number(minutes)?.saturating_mul(60));
            let (place, program) = (Path::new(place), program(folder));
            let sent = random::send(place, sheet()?, &program, lasts, number(seed)?)?;
            writeln!(screen, "{sent} cases with the seed {seed}")
                .map_err(|error| Problem::new("the screen", error))
        }
        _ => Err(Problem::new(
            words.join(" "),
            format!("this command does not exist\n{HELP}"),
        )),
    }
}

fn nothing(_done: ()) -> Vec<Finding> {
    Vec::new()
}

fn number(text: &str) -> Result<u64, Problem> {
    text.parse().map_err(|error| Problem::new(text, error))
}

#[cfg(test)]
mod tests;
