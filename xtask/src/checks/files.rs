//! What is read in the files of the repository, without building anything.

use super::{Answer, Context};
use crate::architecture::{self, Member, Order};
use crate::change::{self, Branch, Change};
use crate::code;
use crate::contracts::{check_contracts, compare_types};
use crate::dependencies::{self, Lock, Manifest};
use crate::finding::{Difference, Finding};
use crate::pages;
use crate::problem::Problem;
use crate::repository::{Page, Repository};
use crate::source::{Source, check_reached, sources};
use crate::workflows;

/// All that is read in the files, without building anything.
pub(super) fn repository(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let pages = repository.pages()?;
    let sources = sources(&pages, &change::specification(repository)?);
    let members = architecture::read_members(repository)?;
    let mut findings = pages::check_required(repository)?;
    findings.extend(pages::check_links(repository, &pages));
    findings.extend(pages::check_language(&pages));
    findings.extend(pages::check_secrets(&repository.everything()?));
    findings.extend(pages::check_names(&repository.files()?));
    findings.extend(pages::check_citations(
        &pages,
        &pages::defined_rules(&pages),
    ));
    findings.extend(pages::check_catalogs(&pages));
    findings.extend(code::check_manifests(&pages));
    findings.extend(workflows::check_workflows(&pages));
    findings.extend(workflows::check_downloads(&pages));
    findings.extend(workflows::check_robot(&pages));
    findings.extend(check_contracts(repository)?);
    findings.extend(shape(repository, &pages, &sources, &members)?);
    findings.extend(libraries_named(repository, &members)?);
    findings.extend(writing(&Order::read(repository)?, &sources));
    let change = context.change()?;
    let of_code = matches!(change.branch, Branch::Issue(_) | Branch::Other(_));
    let differences = compared(repository, &members, Some(&change))?.into_iter();
    let (to_correct, to_bring): (Vec<_>, Vec<_>) =
        differences.partition(|one| of_code && one.touched);
    findings.extend(to_correct.into_iter().map(|one| one.finding));
    if findings.is_empty() && !to_bring.is_empty() {
        return Ok(Answer::Told(
            to_bring.into_iter().map(|one| one.finding).collect(),
        ));
    }
    Ok(Answer::Found(findings))
}

/// The crates against their order (ARC-2).
fn shape(
    repository: &Repository,
    pages: &[Page],
    sources: &[Source],
    members: &[Member],
) -> Result<Vec<Finding>, Problem> {
    let order = Order::read(repository)?;
    let mut findings = architecture::check_crates(&order, members, repository.root());
    findings.extend(architecture::check_folders(&order, &repository.files()?));
    findings.extend(architecture::check_libraries(&order, members, sources));
    findings.extend(architecture::check_pure_crates(&order, pages));
    findings.extend(architecture::check_purity(&order, sources));
    findings.extend(architecture::check_module_names(&order, sources));
    findings.extend(architecture::check_trusted(&order, sources));
    Ok(findings)
}

/// The libraries against the table of the specification (TEC-2, TEC-4).
fn libraries_named(repository: &Repository, members: &[Member]) -> Result<Vec<Finding>, Problem> {
    let technology = repository.read("spec/engineering/technology.md")?;
    let manifest = Manifest::read(repository)?;
    let mut findings = dependencies::check_own_work(&technology);
    findings.extend(dependencies::check_exact(&manifest, members));
    findings.extend(dependencies::check_single_crate(&technology, members));
    findings.extend(dependencies::check_hashes(
        &Lock::read(repository)?,
        members,
    ));
    Ok(findings)
}

/// What the specification and the code both say: the crates with their layer, the libraries with their
/// version, the schemas with their types, and the texts.
fn compared(
    repository: &Repository,
    members: &[Member],
    change: Option<&Change>,
) -> Result<Vec<Difference>, Problem> {
    let main = |path: &str| match change {
        Some(change) => repository.read_at(&change.base, path),
        None => Ok(None),
    };
    let overview = repository.read("spec/architecture/overview.md")?;
    let order = main(architecture::ORDER)?
        .map(|text| Order::of_text(&text))
        .transpose()?;
    let mut differences =
        architecture::compare_crates(&Order::read(repository)?, order.as_ref(), &overview);
    let files = change
        .map(|change| change.files.as_slice())
        .unwrap_or_default();
    let technology = repository.read("spec/engineering/technology.md")?;
    let manifest = main("Cargo.toml")?
        .map(|text| Manifest::of_text(&text))
        .transpose()?;
    differences.extend(dependencies::compare_libraries(
        &technology,
        &Manifest::read(repository)?,
        manifest.as_ref(),
        members,
        files,
    ));
    differences.extend(compare_types(repository, files)?);
    differences.extend(pages::compare_texts(repository, files)?);
    Ok(differences)
}

/// While one stays, somebody has to bring to the code what the specification says.
pub(super) fn differences(context: &Context) -> Result<Answer, Problem> {
    let repository = &context.repository;
    let members = architecture::read_members(repository)?;
    let differences = compared(repository, &members, None)?.into_iter();
    Ok(Answer::Found(differences.map(|one| one.finding).collect()))
}

/// How the code is written (ENG-1).
fn writing(order: &Order, sources: &[Source]) -> Vec<Finding> {
    let mut findings = check_reached(sources);
    findings.extend(code::check_size(sources, &order.exception));
    findings.extend(code::check_forms(sources));
    findings.extend(code::check_parameters(sources));
    findings.extend(code::check_queues(sources));
    findings.extend(code::check_globals(sources));
    findings.extend(code::check_discards(sources));
    findings
}
