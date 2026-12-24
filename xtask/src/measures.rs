//! A change that makes a measure 10 % worse stops until somebody explains it (PRF-1.4).
//!
//! A measure is a line `measure: <name> <number> <unit>` that a bench of a crate writes. The unit is `nanoseconds` or
//! `instructions`. Less is always better.

use std::collections::BTreeMap;
use std::path::Path;

use crate::change::{Change, reasons_for_slower};
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

const RULE: &str = "PRF-1.4";
const TURNS: usize = 10;
const WORSE_BY_PERCENT: u64 = 10;

/// What is measured, with its unit.
type Name = (String, Unit);
type Measures = BTreeMap<Name, Vec<u64>>;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Unit {
    Instructions,
    Nanoseconds,
}

pub(crate) fn check_measures(
    repository: &Repository,
    change: &Change,
) -> Result<Vec<Finding>, Problem> {
    let head = process::read(&mut repository.git(["rev-parse", "HEAD"]))?;
    if head.trim() == change.base || !has_benches(repository)? {
        return Ok(Vec::new());
    }
    let (before, after) = both(repository, &change.base)?;
    let reasons = reasons_for_slower(&change.commits);
    Ok(compare(before, after)
        .into_iter()
        .filter(|(name, _)| !reasons.contains_key(name))
        .map(|(name, reason)| {
            let explain =
                format!("{reason}. If it has to be so, a commit says `Slower: {name}: <reason>`");
            Finding::new(RULE, name, explain)
        })
        .collect())
}

/// The measures of the main branch and those of the change, in the same run and in turns.
fn both(repository: &Repository, base: &str) -> Result<(Measures, Measures), Problem> {
    let folder = repository.root().join("target").join("main-branch");
    // One that a cut run left is only a copy of what git has.
    if folder.exists() {
        remove(repository, &folder)?;
    }
    let path = folder.to_string_lossy();
    process::read(&mut repository.git([
        "worktree", "add", "--quiet", "--detach", "--force", &path, base,
    ]))?;
    let main = Repository::new(&folder);
    let (mut before, mut after) = (Measures::new(), Measures::new());
    if main.exists("Cargo.toml") && has_benches(&main)? {
        for _ in 0..TURNS {
            measure(&main, &mut before)?;
            measure(repository, &mut after)?;
        }
    }
    remove(repository, &folder)?;
    Ok((before, after))
}

fn remove(repository: &Repository, folder: &Path) -> Result<(), Problem> {
    let path = folder.to_string_lossy();
    process::read(&mut repository.git(["worktree", "remove", "--force", "--force", &path]))
        .map(drop)
}

fn has_benches(repository: &Repository) -> Result<bool, Problem> {
    let members = crate::architecture::read_members(repository)?;
    let mut targets = members.iter().flat_map(|member| &member.targets);
    Ok(targets.any(|target| target.kind.iter().any(|kind| kind == "bench")))
}

/// One turn of every bench. It fails if one does not end well or writes a measure with another form.
fn measure(repository: &Repository, measures: &mut Measures) -> Result<(), Problem> {
    let output = process::read(process::cargo(repository.root()).args([
        "bench",
        "--workspace",
        "--benches",
        "--quiet",
    ]))?;
    for line in output
        .lines()
        .filter_map(|line| line.strip_prefix("measure: "))
    {
        let (name, number) = read(line)
            .ok_or_else(|| Problem::new("cargo bench", format!("it is not a measure: `{line}`")))?;
        measures.entry(name).or_default().push(number);
    }
    Ok(())
}

fn read(line: &str) -> Option<(Name, u64)> {
    let mut words = line.split(' ');
    let (name, number, unit) = (words.next()?, words.next()?.parse().ok()?, words.next()?);
    let unit = match unit {
        "instructions" => Unit::Instructions,
        "nanoseconds" => Unit::Nanoseconds,
        _ => return None,
    };
    words
        .next()
        .is_none()
        .then(|| ((name.to_owned(), unit), number))
}

/// The names of those that are worse, with why. One that the main branch does not have is new, and is not compared.
fn compare(before: Measures, mut after: Measures) -> Vec<(String, String)> {
    let mut worse = Vec::new();
    for ((name, unit), main) in before {
        let change = after.remove(&(name.clone(), unit)).unwrap_or_default();
        let (Some(old), Some(new)) = (median(main), median(change.clone())) else {
            continue;
        };
        let limit = old.saturating_mul(WORSE_BY_PERCENT.saturating_add(100));
        let slower = new.saturating_mul(100) >= limit && new > old;
        // Time varies with what else the computer does: also the best turn has to be worse.
        let certain =
            unit == Unit::Instructions || change.iter().min().is_some_and(|best| *best > old);
        if slower && certain {
            let what = format!("{unit:?}").to_lowercase();
            worse.push((
                name,
                format!("from {old} to {new} {what}, {WORSE_BY_PERCENT} % worse or more"),
            ));
        }
    }
    worse
}

fn median(mut turns: Vec<u64>) -> Option<u64> {
    turns.sort_unstable();
    turns.get(turns.len() / 2).copied()
}

#[cfg(test)]
mod tests;
