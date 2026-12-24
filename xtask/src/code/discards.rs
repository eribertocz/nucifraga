//! No result is thrown away with `_ = …`, which no lint sees (ENG-1.4). The other ways are of the lints of `Cargo.toml`.

use crate::finding::Finding;
use crate::source::{Source, Token, reads};

pub(crate) fn check_discards(sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        let tokens = source.product();
        for (at, token) in tokens.iter().enumerate() {
            let previous = at.checked_sub(1).and_then(|before| tokens.get(before));
            let begins = previous.is_some_and(|one| matches!(one.text.as_str(), ";" | "{" | "}"));
            if begins && reads(&tokens, at, &["_", "="]) && is_statement(&tokens, at) {
                findings.push(Finding::new(
                    "ENG-1.4",
                    format!("{}:{}", source.path, token.line),
                    "what this gives is thrown away: if it is an error, nobody sees it",
                ));
            }
        }
    }
    findings
}

/// Whether it ends in `;`. A branch of `select!`, `_ = future => …`, does not.
fn is_statement(tokens: &[&Token], at: usize) -> bool {
    let mut depth: usize = 0;
    for token in tokens.iter().skip(at) {
        match token.text.as_str() {
            "(" | "[" | "{" => depth = depth.saturating_add(1),
            ")" | "]" | "}" if depth == 0 => return true,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            ";" if depth == 0 => return true,
            "=>" if depth == 0 => return false,
            _ => {}
        }
    }
    true
}
