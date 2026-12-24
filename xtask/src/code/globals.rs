//! No global state that changes (ENG-1.12).

use crate::finding::Finding;
use crate::source::{Kind, Source, Token, reads};

/// The types that change behind a shared reference.
const CHANGING: [&str; 12] = [
    "Cell",
    "RefCell",
    "UnsafeCell",
    "OnceCell",
    "LazyCell",
    "OnceLock",
    "LazyLock",
    "Mutex",
    "RwLock",
    "Condvar",
    "OnceBox",
    "ArcSwap",
];

pub(crate) fn check_globals(sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        let tokens = source.product();
        for (at, token) in tokens.iter().enumerate() {
            let local = reads(&tokens, at, &["thread_local", "!"]);
            if local
                || (reads(&tokens, at, &["static"])
                    && changes(tokens.get(at..).unwrap_or_default()))
            {
                findings.push(Finding::new(
                    "ENG-1.12",
                    format!("{}:{}", source.path, token.line),
                    "a global that changes: what a function needs, it receives",
                ));
            }
        }
    }
    findings
}

/// Whether what a `static` declares, up to its value, may change.
fn changes(declaration: &[&Token]) -> bool {
    declaration
        .iter()
        .take_while(|token| !(token.kind == Kind::Sign && matches!(token.text.as_str(), "=" | ";")))
        .filter(|token| token.kind == Kind::Word)
        .any(|token| {
            let word = token.text.as_str();
            word == "mut" || word.starts_with("Atomic") || CHANGING.contains(&word)
        })
}
