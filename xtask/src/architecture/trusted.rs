//! What has to be trusted is small and is a list (ARC-2.5).

use super::order::Order;
use crate::finding::Finding;
use crate::source::Source;

const LIST: &str = "architecture/order.toml";
/// The crates of which some files may be marked.
const WITH_MARKS: [&str; 4] = [
    "crates/nucifraga-engine/",
    "crates/nucifraga-store/",
    "crates/nucifraga-identity/",
    "crates/nucifraga-audit/",
];

pub(crate) fn check_trusted(order: &Order, sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for file in &order.marked.files {
        if !sources.iter().any(|source| source.path == *file) {
            findings.push(Finding::new(
                "ARC-2.5",
                LIST,
                format!("it marks {file}, which does not exist"),
            ));
        }
        if !WITH_MARKS.iter().any(|place| file.starts_with(place)) {
            findings.push(Finding::new(
                "ARC-2.5",
                LIST,
                format!("it marks {file}, of a crate that has no marks"),
            ));
        }
    }
    let crates = &order.trusted.crates;
    let of_crates = |source: &&Source| {
        let owner = source.owner();
        owner.is_some_and(|owner| crates.iter().any(|one| one == owner))
    };
    let of_marks = |source: &&Source| order.marked.files.contains(&source.path);
    let total = lines(sources.iter().filter(of_crates));
    findings.extend(over("the trusted crates", total, order.trusted.maximum));
    let total = lines(sources.iter().filter(of_marks));
    findings.extend(over("the marked files", total, order.marked.maximum));
    findings
}

fn lines<'a>(sources: impl Iterator<Item = &'a Source>) -> usize {
    sources.map(Source::lines_without_tests).sum()
}

fn over(what: &str, total: usize, maximum: usize) -> Option<Finding> {
    (total >= maximum).then(|| {
        Finding::new(
            "ARC-2.5",
            LIST,
            format!("{what} have {total} lines without tests, and have to be under {maximum}"),
        )
    })
}
