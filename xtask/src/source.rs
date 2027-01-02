//! The code in Rust as the checks see it: words and signs, without comments.

mod functions;
mod lexer;
mod modules;

use std::collections::BTreeSet;

pub(crate) use functions::Function;
pub(crate) use lexer::{Kind, Token};
pub(crate) use modules::check_reached;

use crate::architecture::{VERIFIER, VERIFIER_FOLDER};
use crate::repository::Page;

/// A file of code, read once.
pub(crate) struct Source {
    pub(crate) path: String,
    pub(crate) lines: usize,
    pub(crate) tokens: Vec<Token>,
    /// Whether a condition other than `#[cfg(test)]` may leave the whole file out.
    conditional: bool,
}

impl Source {
    pub(crate) fn new(page: &Page) -> Self {
        let mut tokens = lexer::read(&page.content);
        lexer::mark_tests(&mut tokens);
        Self {
            path: page.path.clone(),
            lines: page.content.lines().count(),
            tokens,
            conditional: false,
        }
    }

    /// The crate that owns the file, by its folder in `crates/`, or the separate verifier.
    pub(crate) fn owner(&self) -> Option<&str> {
        match self.path.split_once('/')? {
            ("crates", inside) => inside.split('/').next(),
            (VERIFIER_FOLDER, _) => Some(VERIFIER),
            _ => None,
        }
    }

    /// Each `#[…]` and `#![…]`, whole.
    pub(crate) fn attributes(&self) -> Vec<&[Token]> {
        let mut attributes = Vec::new();
        for (at, pair) in self.tokens.windows(2).enumerate() {
            let [first, second] = pair else { continue };
            let opens = at.saturating_add(if lexer::is_sign(second, "!") { 2 } else { 1 });
            let bracket = self
                .tokens
                .get(opens)
                .is_some_and(|one| lexer::is_sign(one, "["));
            if lexer::is_sign(first, "#") && bracket {
                let end = lexer::closing(&self.tokens, opens);
                attributes.extend(self.tokens.get(at..end));
            }
        }
        attributes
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
        let mut functions = functions::find(&self.tokens);
        for function in &mut functions {
            function.proves &= !self.conditional;
        }
        functions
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

/// The files of code of this repository, without those of the specification. One that only tests bring is a test.
pub(crate) fn sources(pages: &[Page], specification: &[String]) -> Vec<Source> {
    let mut sources: Vec<Source> = pages
        .iter()
        .filter(|page| page.path.ends_with(".rs"))
        .filter(|page| !crate::change::within(&page.path, specification))
        .map(Source::new)
        .collect();
    modules::mark_test_files(&mut sources);
    sources
}

#[cfg(test)]
mod tests;
