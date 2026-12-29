//! The list of what is checked. The CI and the computer of whoever develops run this same one (CIN-1.1).

mod answers;
mod context;
mod files;

use crate::architecture::{self, Order};
use crate::change::{self, Branch};
use crate::dependencies::{self, Index, Lock, Manifest};
use crate::finding::Finding;
use crate::host::check_host;
use crate::measures::check_measures;
use crate::pages;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;
use crate::source::sources;
use crate::suite::{Part, check_suite};

use answers::found;
pub(crate) use answers::{Answer, run};
pub(crate) use context::{Context, Place};
use files::{differences, repository};

/// A part of the list, which a job of the CI may run by itself.
pub(crate) struct Check {
    pub(crate) name: &'static str,
    judge: fn(&Context) -> Result<Answer, Problem>,
}

/// In this order: what takes less goes first, and the two parts of the tests go together.
pub(crate) const LIST: [Check; 11] = [
    Check {
        name: "repository",
        judge: repository,
    },
    Check {
        name: "specification",
        judge: specification,
    },
    Check {
        name: "change",
        judge: change,
    },
    Check {
        name: "host",
        judge: host,
    },
    Check {
        name: "lints",
        judge: lints,
    },
    Check {
        name: "versions",
        judge: versions,
    },
    Check {
        name: "advisories",
        judge: advisories,
    },
    Check {
        name: "libraries",
        judge: libraries,
    },
    Check {
        name: "storage",
        judge: storage,
    },
    Check {
        name: "tests",
        judge: tests,
    },
    Check {
        name: "measures",
        judge: measures,
    },
];

/// What is looked at each week, although nobody changes anything (TEC-4.5).
pub(crate) const WATCH: [Check; 3] = [
    Check {
        name: "specification and code",
        judge: differences,
    },
    Check {
        name: "abandoned",
        judge: abandoned,
    },
    Check {
        name: "advisories",
        judge: advisories,
    },
];

/// The specification keeps its own checks. What they write again has to be already in the change.
fn specification(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let state = || {
        process::read(&mut repository.git(["status", "--porcelain=v1", "--untracked-files=all"]))
    };
    let contents = || process::read(&mut repository.git(["diff"]));
    let before = (state()?, contents()?);
    let python = if cfg!(windows) { "python" } else { "python3" };
    let mut command = std::process::Command::new(python);
    let ended = process::run(command.current_dir(repository.root()).arg("tools/all.py"))?;
    if !ended.success {
        return Ok(found("FLU-1.2", "tools/all.py", ended.everything()));
    }
    if before == (state()?, contents()?) {
        return Ok(Answer::Found(Vec::new()));
    }
    Ok(found(
        "FLU-1.2",
        "tools/all.py",
        "it wrote again what it generates: those files go in the change",
    ))
}

fn change(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let change = context.change()?;
    let specification = change::specification(repository)?;
    let pages = repository.pages()?;
    let sources = sources(&pages, &specification);
    let mut findings: Vec<Finding> = change::check_branch(&change.branch).into_iter().collect();
    findings.extend(change::check_commits(&change.commits, &change.branch));
    findings.extend(change::check_sides(
        &change.files,
        &change.branch,
        &specification,
    ));
    let mut missing = Vec::new();
    if let Branch::Issue(number) = change.branch {
        match context.issue(number)? {
            Some(issue) => {
                findings.extend(change::check_files(&change.files, &issue));
                let plan = issue.plan().map(|path| repository.read(path)).transpose()?;
                findings.extend(change::check_proof(
                    &issue,
                    &plan.unwrap_or_default(),
                    &sources,
                ));
            }
            None => {
                missing.push("the files and the rules of its issue, which the host did not give")
            }
        }
    }
    findings.extend(pages::check_secrets_of_history(&patches(
        repository,
        &change.base,
    )?));
    match context.description()? {
        Some(text) => findings.extend(change::check_reviews(
            &change.files,
            &orders(context, &change.base)?,
            &sources,
            &text,
            &change.commits,
        )),
        None if change.branch == Branch::Main => {}
        None => missing.push("the reviews, which are in the description of the change"),
    }
    Ok(Answer::of(findings, &missing))
}

/// What each commit of the change adds and takes away.
fn patches(repository: &Repository, base: &str) -> Result<String, Problem> {
    process::read(&mut repository.git([
        "log",
        "--patch",
        "--text",
        "--no-color",
        "--no-ext-diff",
        "--format=commit %H",
        &format!("{base}..HEAD"),
    ]))
}

/// The order of the change, and that of the main branch if it has one.
fn orders(context: &Context, base: &str) -> Result<Vec<Order>, Problem> {
    let repository = &context.repository;
    let mut orders = vec![Order::read(repository)?];
    if let Some(text) = repository.read_at(base, architecture::ORDER)? {
        orders.push(Order::of_text(&text)?);
    }
    Ok(orders)
}

fn host(context: &Context) -> Result<Answer, Problem> {
    if context.place == Place::Here {
        return Ok(Answer::NotHere(
            "only the CI reads the settings of the host (FLU-3.1)".to_owned(),
        ));
    }
    let slug = context.slug()?;
    check_host(|address| (context.ask)(&format!("repos/{slug}/{address}"))).map(Answer::Found)
}

fn lints(context: &Context) -> Result<Answer, Problem> {
    let root = context.repository.root();
    let format = process::run(process::cargo(root).args(["fmt", "--all", "--check"]))?;
    if !format.success {
        return Ok(found("CIN-1.1", "cargo fmt", format.everything()));
    }
    // First the product alone, with all that is asked of it; then everything, where the tests of the crates without
    // input or output may read their examples.
    let product: [&str; 2] = ["--lib", "--bins"];
    let everything = ["--all-targets"];
    let admitted = [
        "--allow",
        DISALLOWED[0],
        "--allow",
        DISALLOWED[1],
        "--allow",
        DISALLOWED[2],
    ];
    for (targets, admitted) in [(&product[..], &[][..]), (&everything[..], &admitted[..])] {
        let mut clippy = process::cargo(root);
        clippy.args([
            "clippy",
            "--workspace",
            "--all-features",
            "--locked",
            "--quiet",
        ]);
        clippy
            .args(targets)
            .args(["--", "--deny", "warnings"])
            .args(admitted);
        let ended = process::run(&mut clippy)?;
        if !ended.success {
            return Ok(found("TEC-1.3", "cargo clippy", ended.everything()));
        }
    }
    Ok(Answer::Found(Vec::new()))
}

/// The lists of `clippy.toml` of the crates without input or output (ARC-2.2).
const DISALLOWED: [&str; 3] = [
    "clippy::disallowed_macros",
    "clippy::disallowed_methods",
    "clippy::disallowed_types",
];

/// The age of each version and what is said of them.
fn versions(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let index = Index::of_cargo(repository, context.cargo_home.clone())?;
    let manifest = Manifest::read(repository)?;
    let lock = Lock::read(repository)?;
    let mut findings = dependencies::check_ages(&lock, &manifest, &index, context.today)?;
    findings.extend(dependencies::check_notices(repository)?);
    Ok(Answer::Found(findings))
}

/// Licenses and notices, with `cargo deny`.
fn advisories(context: &Context) -> Result<Answer, Problem> {
    dependencies::check_advisories(&context.repository).map(Answer::Found)
}

fn abandoned(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let index = Index::of_cargo(repository, context.cargo_home.clone())?;
    let manifest = Manifest::read(repository)?;
    dependencies::check_abandoned(&manifest, &index, context.today).map(Answer::Found)
}

/// Every library of the file of versions, on the system that runs it (TEC-2.1).
fn libraries(context: &Context) -> Result<Answer, Problem> {
    let build = process::run(process::cargo(context.repository.root()).args([
        "build",
        "--locked",
        "--quiet",
        "--package",
        "nucifraga-libraries",
        "--all-targets",
    ]))?;
    if build.success {
        return Ok(Answer::Found(Vec::new()));
    }
    Ok(found("TEC-2.1", "cargo build", build.everything()))
}

/// The tests of the storage, which take longer than all the others.
fn storage(context: &Context) -> Result<Answer, Problem> {
    suite(context, Part::Storage)
}

/// The tests of every other crate.
fn tests(context: &Context) -> Result<Answer, Problem> {
    suite(context, Part::Others)
}

fn suite(context: &Context, part: Part) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let sources = sources(&repository.pages()?, &change::specification(repository)?);
    check_suite(repository, &Order::read(repository)?, sources, part).map(Answer::Found)
}

fn measures(context: &Context) -> Result<Answer, Problem> {
    check_measures(&context.repository, &context.change()?).map(Answer::Found)
}

#[cfg(test)]
pub(crate) mod tests;
