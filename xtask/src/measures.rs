//! A change that makes a measure 10 % worse stops until somebody explains it (PRF-1.4).
//!
//! A measure is a line `measure: <name> <numbers> <unit>` that a bench of a crate writes. The unit is `nanoseconds` or
//! `instructions`. Less is always better. The numbers are those of a round, and 95 of each 100 count. If a bench writes
//! several rounds, the best one is that of the turn: a hiccup of the computer spoils one and not all, and what the program
//! does slower every few operations is in all of them.

use std::collections::BTreeMap;
use std::fs;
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
    if head.trim() == change.base {
        return Ok(Vec::new());
    }
    let (before, after) = both(repository, &change.base)?;
    let reasons = reasons_for_slower(&change.commits);
    Ok(compare(&before, &after)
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
    // What a cut run left is only a copy of what git has.
    remove(repository, &folder)?;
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

/// Also what is half removed, which `git worktree remove` does not know.
fn remove(repository: &Repository, folder: &Path) -> Result<(), Problem> {
    if folder.exists() {
        fs::remove_dir_all(folder).map_err(|error| Problem::new("target/main-branch", error))?;
    }
    process::read(&mut repository.git(["worktree", "prune"])).map(drop)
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
    for (name, number) in turn(&output)? {
        measures.entry(name).or_default().push(number);
    }
    Ok(())
}

/// Each measure of a turn, by its best round.
fn turn(output: &str) -> Result<BTreeMap<Name, u64>, Problem> {
    let mut best = BTreeMap::new();
    for line in output
        .lines()
        .filter_map(|line| line.strip_prefix("measure: "))
    {
        let (name, number) = read(line)
            .ok_or_else(|| Problem::new("cargo bench", format!("it is not a measure: `{line}`")))?;
        let known = best.entry(name).or_insert(number);
        *known = number.min(*known);
    }
    Ok(best)
}

/// What a line says of its round.
fn read(line: &str) -> Option<(Name, u64)> {
    let (name, rest) = line.split_once(' ')?;
    let (numbers, unit) = rest.rsplit_once(' ')?;
    let unit = match unit {
        "instructions" => Unit::Instructions,
        "nanoseconds" => Unit::Nanoseconds,
        _ => return None,
    };
    let numbers = numbers.split(' ').map(|number| number.parse().ok());
    let number = of_95(numbers.collect::<Option<_>>()?)?;
    Some(((name.to_owned(), unit), number))
}

/// 95 of each 100 are this or less.
fn of_95(mut numbers: Vec<u64>) -> Option<u64> {
    numbers.sort_unstable();
    numbers.get(numbers.len().saturating_mul(95) / 100).copied()
}

/// The names of those that are worse or that disappear, with why. One that the main branch does not have is new, and is
/// not compared. Where instructions are counted, time is not looked at.
fn compare(before: &Measures, after: &Measures) -> Vec<(String, String)> {
    let mut worse = Vec::new();
    for ((name, unit), main) in before {
        if *unit == Unit::Nanoseconds && before.contains_key(&(name.clone(), Unit::Instructions)) {
            continue;
        }
        let Some(change) = after.get(&(name.clone(), *unit)) else {
            worse.push((
                name.clone(),
                "the main branch measures it and the change does not".to_owned(),
            ));
            continue;
        };
        let (Some(old), Some(new)) = (median(main), median(change)) else {
            continue;
        };
        let limit = old.saturating_mul(WORSE_BY_PERCENT.saturating_add(100));
        let slower = new.saturating_mul(100) >= limit && new > old;
        // Time varies with what else the computer does: also the best turn has to be worse.
        let certain =
            *unit == Unit::Instructions || change.iter().min().is_some_and(|best| *best > old);
        if slower && certain {
            let what = format!("{unit:?}").to_lowercase();
            let reason = format!("from {old} to {new} {what}, {WORSE_BY_PERCENT} % worse or more");
            worse.push((name.clone(), reason));
        }
    }
    worse
}

fn median(turns: &[u64]) -> Option<u64> {
    let mut turns = turns.to_vec();
    turns.sort_unstable();
    turns.get(turns.len() / 2).copied()
}

#[cfg(test)]
mod tests;
