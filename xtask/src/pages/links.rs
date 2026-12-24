//! The links between pages are alive (ENG-2.2).

use std::path::{Component, Path};

use crate::finding::Finding;
use crate::repository::{Page, Repository};

/// The links to other places of the network are not followed: a change would fail for what others do.
pub(crate) fn check_links(repository: &Repository, pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages.iter().filter(|page| page.path.ends_with(".md")) {
        for (number, line) in page.lines() {
            for link in
                links(line).filter(|link| !link.contains("://") && !link.starts_with("mailto:"))
            {
                if let Some(reason) = broken(repository, pages, &page.path, link) {
                    let place = format!("{}:{number}", page.path);
                    findings.push(Finding::new("ENG-2.2", place, reason));
                }
            }
        }
    }
    findings
}

/// What is between parentheses after `](`.
fn links(line: &str) -> impl Iterator<Item = &str> {
    line.split("](")
        .skip(1)
        .filter_map(|rest| rest.split(')').next())
}

fn broken(repository: &Repository, pages: &[Page], from: &str, link: &str) -> Option<String> {
    let (path, heading) = link.split_once('#').unwrap_or((link, ""));
    let target = if path.is_empty() {
        from.to_owned()
    } else {
        resolve(from, path)?
    };
    if !repository.exists(&target) {
        return Some(format!("it links {target}, which does not exist"));
    }
    let page = pages.iter().find(|page| page.path == target)?;
    let exists =
        heading.is_empty() || !target.ends_with(".md") || headings(page).any(|one| one == heading);
    (!exists).then(|| format!("it links #{heading}, which {target} does not have"))
}

/// The path from the root of what a page names from its folder.
fn resolve(from: &str, link: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    let whole = Path::new(from).parent()?.join(link);
    for part in whole.components() {
        match part {
            Component::Normal(part) => parts.push(part.to_str()?),
            Component::ParentDir => {
                parts.pop();
            }
            _ => {}
        }
    }
    Some(parts.join("/"))
}

/// The headings of a page as the host writes them in a link.
fn headings(page: &Page) -> impl Iterator<Item = String> {
    let titles = page.content.lines().filter(|line| line.starts_with('#'));
    titles.map(|line| {
        let title = line.trim_start_matches('#').trim().to_lowercase();
        let kept = title
            .chars()
            .filter(|one| one.is_alphanumeric() || " -_".contains(*one));
        kept.collect::<String>().replace(' ', "-")
    })
}
