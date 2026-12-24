//! Which file brings each one: `mod name;`. With it, a file is a test only if tests alone bring it.

use std::collections::BTreeMap;

use super::lexer::{Kind, is_sign};
use super::{Source, Token};
use crate::finding::Finding;

/// The folders with crates inside, and the tool with another inside, the longest first.
const CRATES: [&str; 3] = ["crates/", "xtask/nucifraga-libraries/", "xtask/"];

/// Whether only tests bring a file, for each one that is brought.
type Reached = BTreeMap<String, bool>;

pub(super) fn mark_test_files(sources: &mut [Source]) {
    let reached = reached(sources);
    for source in sources {
        if reached.get(&source.path) == Some(&true) {
            source.tokens.iter_mut().for_each(|token| token.test = true);
        }
    }
}

/// Code that nobody builds is code without use, and no check of the compiler sees it.
pub(crate) fn check_reached(sources: &[Source]) -> Vec<Finding> {
    let reached = reached(sources);
    let forgotten = sources
        .iter()
        .filter(|source| !reached.contains_key(&source.path));
    forgotten
        .map(|source| {
            Finding::new(
                "ENG-1.8",
                &source.path,
                "no `mod` brings it, so nobody builds it",
            )
        })
        .collect()
}

fn reached(sources: &[Source]) -> Reached {
    let by_path: BTreeMap<&str, &Source> =
        sources.iter().map(|one| (one.path.as_str(), one)).collect();
    let mut reached = Reached::new();
    let mut waiting: Vec<(String, bool)> = Vec::new();
    for source in sources {
        if let Some(only_tests) = begins(&source.path) {
            waiting.push((source.path.clone(), only_tests));
        }
    }
    while let Some((path, only_tests)) = waiting.pop() {
        // What the product brings is of the product, although a test brings it too.
        let known = reached
            .get(&path)
            .is_some_and(|before| !*before || only_tests);
        let Some(source) = by_path.get(path.as_str()).filter(|_| !known) else {
            continue;
        };
        for (name, of_test) in brought(&source.tokens) {
            let places = places(&path, name).into_iter();
            waiting.extend(places.map(|place| (place, only_tests || of_test)));
        }
        reached.insert(path, only_tests);
    }
    reached
}

/// Whether Cargo begins to build in this file, and if it does, whether it is only for tests or benches.
fn begins(path: &str) -> Option<bool> {
    let place = CRATES.iter().find_map(|folder| {
        let rest = path.strip_prefix(folder)?;
        if *folder == "crates/" {
            rest.split_once('/').map(|(_, inside)| inside)
        } else {
            Some(rest)
        }
    })?;
    let parts: Vec<&str> = place.split('/').collect();
    match parts.as_slice() {
        ["build.rs"] | ["src", "lib.rs" | "main.rs"] | ["src", "bin", _] => Some(false),
        ["tests" | "benches", _] => Some(true),
        _ => None,
    }
}

/// The names after `mod` that have no braces, with whether they are only for tests.
fn brought(tokens: &[Token]) -> impl Iterator<Item = (&str, bool)> {
    tokens.windows(3).filter_map(|three| match three {
        [keyword, name, end]
            if keyword.kind == Kind::Word && keyword.text == "mod" && is_sign(end, ";") =>
        {
            Some((name.text.as_str(), keyword.test))
        }
        _ => None,
    })
}

/// The two files where the compiler looks for a module.
fn places(path: &str, name: &str) -> [String; 2] {
    let (folder, file) = path.rsplit_once('/').unwrap_or(("", path));
    let beside = begins(path).is_some() || file == "mod.rs";
    let folder = if beside {
        folder
    } else {
        path.trim_end_matches(".rs")
    };
    [
        format!("{folder}/{name}.rs"),
        format!("{folder}/{name}/mod.rs"),
    ]
}
