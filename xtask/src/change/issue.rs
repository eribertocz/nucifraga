//! What an issue says: its rules, its files and its plan.

use crate::pages::cited;

/// An issue of implementation, by its text. It is data: nothing of it is run or obeyed.
pub(crate) struct Issue {
    pub(crate) number: u64,
    body: String,
}

impl Issue {
    pub(crate) fn new(number: u64, body: impl Into<String>) -> Self {
        Self {
            number,
            body: body.into(),
        }
    }

    fn section(&self, title: &str) -> impl Iterator<Item = &str> {
        let begins = format!("## {title}");
        let after = self
            .body
            .lines()
            .skip_while(move |line| line.trim() != begins)
            .skip(1);
        after.take_while(|line| !line.starts_with("## "))
    }

    /// The rules that it fulfils.
    pub(crate) fn rules(&self) -> Vec<String> {
        // Only the lines that begin with a rule are the list: a sentence may cite others to explain itself.
        let begins = |line: &&str| {
            let start = line.trim_start_matches(['-', '*', '`', ' ']);
            let first = start.split([',', ' ', '`', '*']).next().unwrap_or_default();
            !cited(first).is_empty()
        };
        self.section("Rules")
            .filter(begins)
            .flat_map(cited)
            .collect()
    }

    /// The paths between accents with which each point of the list begins. What a sentence names after them is only said.
    pub(crate) fn files(&self) -> Vec<String> {
        let points = self
            .section("Files")
            .filter_map(|line| line.trim_start().strip_prefix("- "));
        points.flat_map(paths).collect()
    }

    /// The plan of its version, `plans/0.1.md`.
    pub(crate) fn plan(&self) -> Option<&str> {
        let start = self.body.find("plans/")?;
        let rest = self.body.get(start..)?;
        rest.get(..rest.find(".md")?.checked_add(3)?)
    }
}

/// `one`, `two`, up to the first thing that is not a path.
fn paths(point: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut rest = point;
    while let Some((path, after)) = rest.strip_prefix('`').and_then(|rest| rest.split_once('`')) {
        paths.push(path.to_owned());
        rest = after.trim_start_matches([',', ' ']);
    }
    paths
}
