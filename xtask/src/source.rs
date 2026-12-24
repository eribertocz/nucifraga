//! The code in Rust as the checks see it: words and signs, without comments.

mod functions;
mod lexer;

use std::collections::BTreeSet;

pub(crate) use functions::Function;
pub(crate) use lexer::{Kind, Token};

use crate::repository::Page;

/// A file of code, read once.
pub(crate) struct Source {
    pub(crate) path: String,
    pub(crate) lines: usize,
    pub(crate) tokens: Vec<Token>,
}

impl Source {
    pub(crate) fn new(page: &Page) -> Self {
        let mut tokens = lexer::read(&page.content);
        if only_for_tests(&page.path) {
            tokens.iter_mut().for_each(|token| token.test = true);
        } else {
            lexer::mark_tests(&mut tokens);
        }
        Self {
            path: page.path.clone(),
            lines: page.content.lines().count(),
            tokens,
        }
    }

    /// The crate that owns the file, by its folder in `crates/`.
    pub(crate) fn owner(&self) -> Option<&str> {
        self.path.strip_prefix("crates/")?.split('/').next()
    }

    /// The code of the product: what is not of a test.
    pub(crate) fn product(&self) -> Vec<&Token> {
        self.tokens.iter().filter(|token| !token.test).collect()
    }

    /// Its lines without those of tests. A file that is only for tests has none.
    pub(crate) fn lines_without_tests(&self) -> usize {
        if self.tokens.iter().all(|token| token.test) && !self.tokens.is_empty() {
            return 0;
        }
        self.lines.saturating_sub(self.test_lines().len())
    }

    /// The lines that belong to a test.
    pub(crate) fn test_lines(&self) -> BTreeSet<usize> {
        let mut lines = BTreeSet::new();
        for run in self.tokens.chunk_by(|one, other| one.test == other.test) {
            if let (Some(first), Some(last)) = (run.first(), run.last())
                && first.test
            {
                lines.extend(first.line..=last.line);
            }
        }
        lines
    }

    pub(crate) fn functions(&self) -> Vec<Function<'_>> {
        functions::find(&self.tokens)
    }
}

/// Whether a position of the code reads exactly these words and signs.
pub(crate) fn reads(tokens: &[&Token], from: usize, words: &[&str]) -> bool {
    tokens.get(from..).is_some_and(|rest| {
        rest.len() >= words.len()
            && rest
                .iter()
                .zip(words)
                .all(|(token, word)| token.kind != Kind::Text && token.text == *word)
    })
}

/// The files of code of this repository, without those of the specification.
pub(crate) fn sources(pages: &[Page], specification: &[String]) -> Vec<Source> {
    pages
        .iter()
        .filter(|page| page.path.ends_with(".rs"))
        .filter(|page| !crate::change::within(&page.path, specification))
        .map(Source::new)
        .collect()
}

/// By its place: `tests.rs`, and what is under `tests/` or `benches/`.
fn only_for_tests(path: &str) -> bool {
    path.split('/')
        .any(|part| matches!(part, "tests" | "tests.rs" | "benches"))
}

#[cfg(test)]
mod tests;
