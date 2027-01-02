//! Which file brings each one: `mod name;`. With it, a file is a test only if tests alone bring it.

use std::collections::BTreeMap;

use super::functions::is_conditional;
use super::lexer::{Kind, closing, is_sign};
use super::{Source, Token};
use crate::finding::Finding;

/// The folders with crates inside, the separate verifier, and the tool with another inside, the longest first.
const CRATES: [&str; 4] = ["crates/", "verify/", "xtask/nucifraga-libraries/", "xtask/"];

/// How a file is brought: by the product or by tests alone, and by a `mod` that may be left out or not.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Way {
    only_tests: bool,
    conditional: bool,
}

/// The best way of each file: what the product brings is of the product, although a test brings it too.
type Reached = BTreeMap<String, Way>;

pub(super) fn mark_test_files(sources: &mut [Source]) {
    let reached = reached(sources);
    for source in sources {
        let way = reached.get(&source.path);
        source.conditional = way.is_some_and(|way| way.conditional);
        if way.is_some_and(|way| way.only_tests) {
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
    let mut waiting: Vec<(String, Way)> = Vec::new();
    for source in sources {
        if let Some(only_tests) = begins(&source.path) {
            let way = Way {
                only_tests,
                conditional: false,
            };
            waiting.push((source.path.clone(), way));
        }
    }
    while let Some((path, way)) = waiting.pop() {
        let known = reached.get(&path).is_some_and(|before| *before <= way);
        let Some(source) = by_path.get(path.as_str()).filter(|_| !known) else {
            continue;
        };
        for (name, of_mod) in brought(&source.tokens) {
            let way = Way {
                only_tests: way.only_tests || of_mod.only_tests,
                conditional: way.conditional || of_mod.conditional,
            };
            waiting.extend(places(&path, &name).map(|place| (place, way)));
        }
        reached.insert(path, way);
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
        ["build.rs"]
        | ["src", "lib.rs" | "main.rs"]
        | ["src", "bin", _]
        | ["src", "bin", _, "main.rs"] => Some(false),
        ["tests" | "benches", _] => Some(true),
        _ => None,
    }
}

/// Each `mod name;`, as `outer/name` if it is inside `mod outer { … }`.
fn brought(tokens: &[Token]) -> Vec<(String, Way)> {
    let mut found = Vec::new();
    let mut inside: Vec<(&str, usize, bool)> = Vec::new();
    for (at, three) in tokens.windows(3).enumerate() {
        inside.retain(|(_, end, _)| at < *end);
        let [keyword, name, next] = three else {
            continue;
        };
        if keyword.kind != Kind::Word || keyword.text != "mod" {
            continue;
        }
        let conditional = is_conditional(tokens, at);
        if is_sign(next, "{") {
            inside.push((
                &name.text,
                closing(tokens, at.saturating_add(2)),
                conditional,
            ));
        } else if is_sign(next, ";") {
            let outer = inside.iter().map(|(name, ..)| *name);
            let path: Vec<&str> = outer.chain([name.text.as_str()]).collect();
            let way = Way {
                only_tests: keyword.test,
                conditional: conditional || inside.iter().any(|(.., conditional)| *conditional),
            };
            found.push((path.join("/"), way));
        }
    }
    found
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
