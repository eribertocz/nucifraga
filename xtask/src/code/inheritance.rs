//! Every crate obeys the lints of the workspace, and no line silences one (TEC-1.3, FLU-6.5).

use crate::finding::Finding;
use crate::repository::Page;
use crate::source::{Kind, Source, reads};

/// The words that lower a lint.
const SILENCERS: [&str; 3] = ["allow", "expect", "warn"];

pub(crate) fn check_inheritance(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages {
        if page.path == "Cargo.toml" || !page.path.ends_with("/Cargo.toml") {
            continue;
        }
        let inherits = page.content.parse::<toml::Table>().is_ok_and(|manifest| {
            let lints = manifest
                .get("lints")
                .and_then(|lints| lints.get("workspace"));
            lints.and_then(toml::Value::as_bool) == Some(true)
        });
        if !inherits {
            findings.push(Finding::new(
                "TEC-1.3",
                &page.path,
                "it does not take the lints of the workspace: `[lints]` with `workspace = true`",
            ));
        }
    }
    findings
}

pub(crate) fn check_silenced(sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        let tokens: Vec<_> = source.tokens.iter().collect();
        for (at, token) in tokens.iter().enumerate() {
            if !(reads(&tokens, at, &["#", "["]) || reads(&tokens, at, &["#", "!", "["])) {
                continue;
            }
            let attribute = tokens.iter().skip(at).take_while(|token| token.text != "]");
            let words: Vec<_> = attribute
                .filter(|token| token.kind != Kind::Text)
                .map(|token| token.text.as_str())
                .collect();
            let silences = words
                .windows(2)
                .any(|pair| matches!(pair, [word, "("] if SILENCERS.contains(word)));
            if silences {
                findings.push(Finding::new(
                    "TEC-1.3",
                    format!("{}:{}", source.path, token.line),
                    "it silences a check of the compiler, and only the maintainer accepts that",
                ));
            }
        }
    }
    findings
}
