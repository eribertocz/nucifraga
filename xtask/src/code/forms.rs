//! Forms of the language that would hide code from the checks or from the compiler. The crates do without them.

use crate::finding::Finding;
use crate::source::{Kind, Source, Token, reads};

/// The words that lower a lint.
const SILENCERS: [&str; 3] = ["allow", "expect", "warn"];

pub(crate) fn check_forms(sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        let mut refuse = |line: usize, (rule, reason): (&'static str, &str)| {
            findings.push(Finding::new(
                rule,
                format!("{}:{line}", source.path),
                reason,
            ));
        };
        for attribute in source.attributes() {
            if let Some(fault) = fault_of_attribute(attribute) {
                refuse(attribute.first().map_or(0, |token| token.line), fault);
            }
        }
        let tokens: Vec<&Token> = source.tokens.iter().collect();
        if reads(&tokens, 0, &["#", "!"]) && !reads(&tokens, 0, &["#", "!", "["]) {
            refuse(1, ("ENG-1.16", "a first line `#!` is only for scripts"));
        }
        for (at, token) in tokens.iter().enumerate() {
            if reads(&tokens, at, &["include", "!"]) {
                refuse(
                    token.line,
                    (
                        "ENG-1.16",
                        "`include!` brings code that is in no file of code: use `mod`",
                    ),
                );
            }
        }
    }
    findings
}

fn fault_of_attribute(attribute: &[Token]) -> Option<(&'static str, &'static str)> {
    let words: Vec<&str> = attribute
        .iter()
        .filter(|token| token.kind != Kind::Text)
        .map(|token| token.text.as_str())
        .collect();
    let has = |pair: [&str; 2]| words.windows(2).any(|two| two == pair);
    if SILENCERS.iter().any(|word| has([word, "("])) {
        Some((
            "TEC-1.3",
            "it silences a check of the compiler, and only the maintainer accepts that",
        ))
    } else if words.contains(&"$") {
        Some((
            "TEC-1.3",
            "an attribute made by a macro may silence a check: write it whole",
        ))
    } else if has(["path", "="]) {
        Some((
            "ENG-1.16",
            "`#[path]` brings code from another place: a module is in its own file",
        ))
    } else if words.contains(&"rustfmt") {
        Some((
            "ENG-1.1",
            "it leaves code without its format, and then its lines say nothing",
        ))
    } else if words.contains(&"ignore") {
        Some(("TST-1.1", "a test that is ignored proves nothing"))
    } else if words.iter().any(|word| matches!(*word, "cfg" | "cfg_attr")) && is_constant(&words) {
        Some((
            "ENG-1.8",
            "a condition that never changes: nobody builds this code, or it needs none",
        ))
    } else {
        None
    }
}

/// `any()`, `all()`, `true` and `false` do not depend on anything.
fn is_constant(words: &[&str]) -> bool {
    let empty = |three: &[&str]| matches!(three, ["any" | "all", "(", ")"]);
    words.windows(3).any(empty) || words.iter().any(|word| matches!(*word, "true" | "false"))
}
