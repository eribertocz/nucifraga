//! No secret in the repository, found by its form (CIN-1.4). What is found is never shown (ENG-1.13).

use crate::finding::Finding;
use crate::repository::Page;

/// What a secret of a known kind begins with, and how long is at least what follows.
const FORMS: [(&str, usize); 16] = [
    ("ghp_", 36),
    ("gho_", 36),
    ("ghu_", 36),
    ("ghs_", 36),
    ("ghr_", 36),
    ("github_pat_", 40),
    ("glpat-", 20),
    ("npm_", 36),
    ("AKIA", 16),
    ("ASIA", 16),
    ("AIza", 35),
    ("xoxb-", 20),
    ("xoxp-", 20),
    ("sk-", 32),
    ("sk_live_", 20),
    ("AGE-SECRET-KEY-", 40),
];

pub(crate) fn check_secrets(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages {
        for (number, line) in page.lines() {
            if let Some(kind) = secret(line) {
                findings.push(Finding::new(
                    "CIN-1.4",
                    format!("{}:{number}", page.path),
                    format!(
                        "it holds what looks like a secret: {kind}. Withdraw it where it was made"
                    ),
                ));
            }
        }
    }
    findings
}

/// The kind of the secret of a line, never its content.
fn secret(line: &str) -> Option<String> {
    let begins = line.contains("-----BEGIN ");
    if begins && line.contains("PRIVATE KEY") {
        return Some("a private key".to_owned());
    }
    line.split(|one: char| !(one.is_ascii_alphanumeric() || "_-.".contains(one)))
        .find_map(|word| {
            let form = FORMS.iter().find(|(start, least)| {
                word.strip_prefix(start)
                    .is_some_and(|rest| long_enough(rest, *least))
            });
            let known = form.map(|(start, _)| format!("a token that begins with `{start}`"));
            known.or_else(|| is_signed_token(word).then(|| "a signed token".to_owned()))
        })
}

fn long_enough(rest: &str, least: usize) -> bool {
    let secret = rest.chars().take_while(|one| *one != '.').count();
    secret >= least && rest.chars().any(|one| one.is_ascii_digit())
}

/// Three parts in base64url, the first two of them objects of JSON.
fn is_signed_token(word: &str) -> bool {
    let parts: Vec<&str> = word.split('.').collect();
    matches!(parts.as_slice(), [head, body, signature]
        if head.starts_with("eyJ") && body.starts_with("eyJ") && signature.len() >= 20)
}
