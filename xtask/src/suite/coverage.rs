//! How much of the code the suite runs, by regions, as the compiler divides it (TST-2.1).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::architecture::Order;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::source::Source;

const RULE: &str = "TST-2.1";
/// The last layer of what must always hold.
const LAST_STRICT_LAYER: u8 = 4;
const STRICT: usize = 95;
const COMMON: usize = 85;
/// A region of code, and not of what is skipped, of a macro or of a branch.
const CODE: u64 = 0;

#[derive(Deserialize)]
struct Export {
    data: Vec<Data>,
}

#[derive(Deserialize)]
struct Data {
    functions: Vec<Function>,
}

#[derive(Deserialize)]
struct Function {
    filenames: Vec<String>,
    regions: Vec<Region>,
}

/// Its first line and column, its last ones, how many times it was run, its file, the one of its macro, and its kind.
type Region = (usize, usize, usize, usize, u64, usize, usize, u64);

/// How many regions there are, and how many were run.
#[derive(Default)]
struct Count {
    all: usize,
    run: usize,
}

pub(super) fn check(
    export: &str,
    root: &Path,
    order: &Order,
    sources: &[Source],
) -> Result<Vec<Finding>, Problem> {
    let export: Export =
        serde_json::from_str(export).map_err(|error| Problem::new("llvm-cov", error))?;
    let mut counts: BTreeMap<(String, usize), Count> = BTreeMap::new();
    for ((path, ..), run) in regions(&export, root, sources) {
        let count = counts.entry(asked(order, path)).or_default();
        count.all = count.all.saturating_add(1);
        count.run = count.run.saturating_add(usize::from(run));
    }
    let short = counts.into_iter().filter(|((_, least), count)| {
        count.run.saturating_mul(100) < least.saturating_mul(count.all)
    });
    Ok(short
        .map(|((name, least), Count { all, run })| {
            let reason =
                format!("the tests run {run} of its {all} regions, and {least} % is asked");
            Finding::new(RULE, name, reason)
        })
        .collect())
}

/// The place of a region: its file, its first line and column, and its last ones.
type Place<'a> = (&'a str, usize, usize, usize, usize);

/// Each region of the product once, although several programs or types bring it, with whether any of them was run.
fn regions<'a>(export: &Export, root: &Path, sources: &'a [Source]) -> BTreeMap<Place<'a>, bool> {
    let root = format!("{}/", root.display()).replace('\\', "/");
    let known: BTreeMap<&str, _> = sources
        .iter()
        .filter(|source| source.lines_without_tests() > 0)
        .map(|source| (source.path.as_str(), source.test_lines()))
        .collect();
    let mut regions = BTreeMap::new();
    for function in export.data.iter().flat_map(|data| &data.functions) {
        for (line, column, last_line, last_column, count, file, _, kind) in &function.regions {
            let path = function
                .filenames
                .get(*file)
                .map(|path| path.replace('\\', "/"));
            let path = path
                .as_deref()
                .map(|path| path.strip_prefix(&root).unwrap_or(path));
            let Some((path, of_tests)) = path.and_then(|path| known.get_key_value(path)) else {
                continue;
            };
            if *kind == CODE && !of_tests.contains(line) {
                let place = (*path, *line, *column, *last_line, *last_column);
                let run = regions.entry(place).or_insert(false);
                *run |= *count > 0;
            }
        }
    }
    regions
}

/// With whom a file is counted, and how much is asked of them: a marked file by itself, the others with their crate.
fn asked(order: &Order, path: &str) -> (String, usize) {
    if order.marks(path) {
        return (path.to_owned(), STRICT);
    }
    let mut parts = path.split('/');
    let name = match parts.next() {
        Some("crates") => parts.next().unwrap_or_default(),
        other => other.unwrap_or_default(),
    };
    let strict = order
        .layer_of(name)
        .is_some_and(|layer| layer <= LAST_STRICT_LAYER);
    (name.to_owned(), if strict { STRICT } else { COMMON })
}
