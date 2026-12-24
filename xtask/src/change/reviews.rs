//! What has to be reviewed twice names its two reviews (FLU-1.3).

use std::collections::BTreeSet;

use super::Commit;
use crate::architecture::Order;
use crate::finding::Finding;
use crate::source::{Kind, Source};

const RULE: &str = "FLU-1.3";
const REVIEWS: usize = 2;
/// A shorter part of a hash may be of several commits.
const SHORTEST_COMMIT: usize = 7;

/// A row of the table of reviews of a change.
struct Review<'a> {
    session: &'a str,
    commit: &'a str,
    result: &'a str,
}

/// The only result with which a review counts.
const GOOD: &str = "nothing blocking";

/// `orders` has the order of the change and that of the main branch: taking a crate from its lists does not take away
/// its reviews. A review counts only with nothing blocking.
pub(crate) fn check_reviews(
    files: &[String],
    orders: &[Order],
    sources: &[Source],
    description: &str,
    commits: &[Commit],
) -> Vec<Finding> {
    let Some(cause) = files.iter().find(|file| {
        orders
            .iter()
            .any(|order| asks_for_two(file, order, sources))
    }) else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    let reviews = reviews(description);
    for review in &reviews {
        let known = review.commit.len() >= SHORTEST_COMMIT
            && commits
                .iter()
                .any(|commit| commit.hash.starts_with(review.commit));
        if !known {
            let reason = format!("its commit `{}` is not of this change", review.commit);
            findings.push(Finding::new(
                RULE,
                format!("review of {}", review.session),
                reason,
            ));
        }
    }
    let sessions: BTreeSet<&str> = reviews
        .iter()
        .filter(|review| review.result == GOOD)
        .map(|review| review.session)
        .collect();
    if sessions.len() < REVIEWS {
        let reason = format!(
            "it asks for {REVIEWS} reviews by different sessions with the result `{GOOD}`, and the description of the change has {}",
            sessions.len()
        );
        findings.push(Finding::new(RULE, cause, reason));
    }
    findings
}

/// By its place, or because it names a library of cryptography.
fn asks_for_two(file: &str, order: &Order, sources: &[Source]) -> bool {
    let cryptography = order.cryptography();
    let source = sources
        .iter()
        .find(|source| source.path == file && source.owner().is_some());
    order.asks_for_two_reviews(file)
        || source.is_some_and(|source| {
            source
                .tokens
                .iter()
                .any(|token| token.kind == Kind::Word && cryptography.contains(&token.text))
        })
}

/// The rows of the section "Reviews" that are filled in.
fn reviews(description: &str) -> Vec<Review<'_>> {
    let (_, after) = description.split_once("## Reviews").unwrap_or_default();
    let section = after.split("\n## ").next().unwrap_or_default();
    let rows = section
        .lines()
        .filter_map(|line| line.trim().strip_prefix('|'))
        .skip(2);
    rows.filter_map(|row| {
        let mut cells = row.split('|').map(|cell| cell.trim().trim_matches('`'));
        let (session, commit, result) = (cells.next()?, cells.next()?, cells.next()?);
        (!session.is_empty() && !commit.is_empty()).then_some(Review {
            session,
            commit,
            result,
        })
    })
    .collect()
}
