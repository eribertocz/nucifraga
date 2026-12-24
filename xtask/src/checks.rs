//! The list of what is checked. The CI and the computer of whoever develops run this same one (CIN-1.1).

mod answers;
mod context;

use crate::architecture::{self, Order};
use crate::change::{self, Branch};
use crate::code;
use crate::contracts::check_contracts;
use crate::dependencies::{self, Index, Lock, Manifest};
use crate::finding::Finding;
use crate::host::check_host;
use crate::measures::check_measures;
use crate::pages;
use crate::problem::Problem;
use crate::process;
use crate::source::sources;
use crate::suite::check_suite;
use crate::workflows;

use answers::found;
pub(crate) use answers::{Answer, run};
pub(crate) use context::{Context, Place};

/// A part of the list, which a job of the CI may run by itself.
pub(crate) struct Check {
    pub(crate) name: &'static str,
    judge: fn(&Context) -> Result<Answer, Problem>,
}

/// In this order: what takes less goes first.
pub(crate) const LIST: [Check; 9] = [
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
        name: "dependencies",
        judge: dependencies,
    },
    Check {
        name: "libraries",
        judge: libraries,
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

/// All that is read in the files, without building anything.
fn repository(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let pages = repository.pages()?;
    let sources = sources(&pages, &change::specification(repository)?);
    let order = Order::read(repository)?;
    let members = architecture::read_members(repository)?;
    let technology = repository.read("spec/engineering/technology.md")?;
    let manifest = Manifest::read(repository)?;
    let mut findings = pages::check_required(repository)?;
    findings.extend(pages::check_links(repository, &pages));
    findings.extend(pages::check_language(&pages));
    findings.extend(pages::check_secrets(&pages));
    findings.extend(pages::check_citations(
        &pages,
        &pages::defined_rules(&pages),
    ));
    findings.extend(pages::check_catalogs(&pages));
    findings.extend(architecture::check_crates(&order, &members, &sources));
    findings.extend(architecture::check_purity(&order, &sources));
    findings.extend(architecture::check_module_names(&order, &sources));
    findings.extend(architecture::check_trusted(&order, &sources));
    findings.extend(code::check_size(&sources, &order.exception));
    findings.extend(code::check_parameters(&sources));
    findings.extend(code::check_queues(&sources));
    findings.extend(code::check_globals(&sources));
    findings.extend(code::check_discards(&sources));
    findings.extend(code::check_silenced(&sources));
    findings.extend(code::check_inheritance(&pages));
    findings.extend(dependencies::check_closed_list(
        &technology,
        &manifest,
        &members,
    ));
    findings.extend(dependencies::check_single_crate(&technology, &members));
    findings.extend(dependencies::check_hashes(&Lock::read(repository)?));
    findings.extend(workflows::check_workflows(&pages));
    findings.extend(workflows::check_robot(&pages));
    findings.extend(check_contracts(repository)?);
    Ok(Answer::Found(findings))
}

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
    match context.description()? {
        Some(text) => {
            let order = Order::read(repository)?;
            findings.extend(change::check_reviews(
                &change.files,
                &order,
                &sources,
                &text,
                &change.commits,
            ));
        }
        None if change.branch == Branch::Main => {}
        None => missing.push("the reviews, which are in the description of the change"),
    }
    Ok(Answer::of(findings, &missing))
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
    let clippy = process::run(process::cargo(root).args([
        "clippy",
        "--workspace",
        "--all-targets",
        "--locked",
        "--quiet",
        "--",
        "--deny",
        "warnings",
    ]))?;
    if clippy.success {
        return Ok(Answer::Found(Vec::new()));
    }
    Ok(found("TEC-1.3", "cargo clippy", clippy.everything()))
}

fn dependencies(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let index = Index::of_cargo(repository, context.cargo_home.clone())?;
    let manifest = Manifest::read(repository)?;
    let mut findings =
        dependencies::check_ages(&Lock::read(repository)?, &manifest, &index, context.today)?;
    findings.extend(dependencies::check_advisories(repository)?);
    findings.extend(dependencies::check_notices(repository)?);
    Ok(Answer::Found(findings))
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

fn tests(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let sources = sources(&repository.pages()?, &change::specification(repository)?);
    check_suite(repository, &Order::read(repository)?, &sources).map(Answer::Found)
}

fn measures(context: &Context) -> Result<Answer, Problem> {
    check_measures(&context.repository, &context.change()?).map(Answer::Found)
}

/// What is looked at each week, although nobody changes anything (TEC-4.5).
pub(crate) fn watch_libraries(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let index = Index::of_cargo(repository, context.cargo_home.clone())?;
    let mut findings =
        dependencies::check_abandoned(&Manifest::read(repository)?, &index, context.today)?;
    findings.extend(dependencies::check_advisories(repository)?);
    Ok(Answer::Found(findings))
}

#[cfg(test)]
pub(crate) mod tests;
