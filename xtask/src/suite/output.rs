//! What two runs of the suite say, without what the clock and the order of the threads change.

use std::collections::BTreeMap;

use crate::finding::Finding;

/// What a run says, by test: what each one printed, in its order, and how it ended.
type Said = BTreeMap<String, Vec<String>>;

pub(super) fn compare(first: &str, second: &str) -> Vec<Finding> {
    let (first, second) = (read(first), read(second));
    let mut names: Vec<&String> = first.keys().chain(second.keys()).collect();
    names.sort_unstable();
    names.dedup();
    let different = names
        .into_iter()
        .filter(|name| first.get(*name) != second.get(*name));
    different
        .map(|name| {
            Finding::new(
                "ENG-1.11",
                name,
                "two runs do not say the same: a clock, chance or a map without order comes out",
            )
        })
        .collect()
}

fn read(output: &str) -> Said {
    let mut said = Said::new();
    let mut test: Option<String> = None;
    for line in output.lines() {
        if let Some(name) = line
            .strip_prefix("---- ")
            .and_then(|rest| rest.strip_suffix(" stdout ----"))
        {
            test = Some(name.to_owned());
        } else if matches!(line, "successes:" | "failures:") || line.starts_with("test result: ") {
            test = None;
        }
        let (name, line) = match (
            &test,
            line.strip_prefix("test ")
                .and_then(|rest| rest.split_once(" ... ")),
        ) {
            (Some(name), _) => (name.clone(), line),
            (None, Some((name, result))) => (name.to_owned(), result),
            (None, None) => continue,
        };
        said.entry(name).or_default().push(line.to_owned());
    }
    // The tests end in the order of their threads, and two crates may have one with the same name.
    said
}
