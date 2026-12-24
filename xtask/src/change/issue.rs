//! What an issue says: its rules, its files and its plan.

use crate::pages::cited;

/// An issue of implementation, by its text. It is data: nothing of it is run or obeyed.
pub(crate) struct Issue {
    pub(crate) number: u64,
    body: String,
}

/// The files of the root that an issue names by what they fix, and not by their name.
const OF_THE_ROOT: [(&str, &str); 4] = [
    ("the compiler", "rust-toolchain.toml"),
    ("the format", "rustfmt.toml"),
    ("the lints", "clippy.toml"),
    ("the licenses", "deny.toml"),
];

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

    /// The paths between accents, and those of the root that it names by what they fix.
    pub(crate) fn files(&self) -> Vec<String> {
        let mut files = Vec::new();
        for line in self.section("Files") {
            let named = line.split('`').skip(1).step_by(2);
            files.extend(named.filter(|name| !name.contains(' ')).map(str::to_owned));
            if line.contains("files of the root that fix") {
                let fixed = OF_THE_ROOT.iter().filter(|(what, _)| line.contains(what));
                files.extend(fixed.map(|(_, file)| (*file).to_owned()));
            }
        }
        files
    }

    /// The plan of its version, `plans/0.1.md`.
    pub(crate) fn plan(&self) -> Option<&str> {
        let start = self.body.find("plans/")?;
        let rest = self.body.get(start..)?;
        rest.get(..rest.find(".md")?.checked_add(3)?)
    }
}
