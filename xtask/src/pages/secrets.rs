//! No secret in the repository, found by its form (CIN-1.4). What is found is never shown (ENG-1.13).

use crate::finding::Finding;
use crate::repository::Page;

/// What a secret of a known kind begins with, and how long is at least what follows.
const FORMS: [(&str, usize); 19] = [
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
    ("rk_live_", 20),
    ("hf_", 30),
    ("xapp-", 20),
    ("AGE-SECRET-KEY-", 40),
];

/// `pages` are all the files, also those that are not text.
pub(crate) fn check_secrets(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages {
        for (number, line) in page.lines() {
            findings.extend(refused(line, || format!("{}:{number}", page.path)));
        }
    }
    findings
}

/// What each commit adds, as `git log --patch` writes it after a line `commit <hash>`: a secret that a later commit
/// takes away stays in the history.
pub(crate) fn check_secrets_of_history(patches: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut commit = "";
    for line in patches.lines() {
        if line.starts_with("commit ") {
            commit = line;
        } else if let Some(added) = line.strip_prefix('+') {
            findings.extend(refused(added, || commit.to_owned()));
        }
    }
    findings
}

fn refused(line: &str, place: impl Fn() -> String) -> Option<Finding> {
    let kind = secret(line)?;
    let reason =
        format!("it holds what looks like a secret: {kind}. Withdraw it where it was made");
    Some(Finding::new("CIN-1.4", place(), reason))
}

/// The kind of the secret of a line, never its content.
fn secret(line: &str) -> Option<String> {
    if line.split("-----BEGIN ").skip(1).any(is_private_key) {
        return Some("a private key".to_owned());
    }
    if line.split("://").skip(1).any(has_password) {
        return Some("an address with its password".to_owned());
    }
    let words = line.split(|one: char| !(one.is_ascii_alphanumeric() || "_-.".contains(one)));
    words.into_iter().find_map(|word| {
        let form = FORMS
            .iter()
            .find(|(start, least)| holds(word, start, *least));
        let known = form.map(|(start, _)| format!("a token that begins with `{start}`"));
        known.or_else(|| is_signed_token(word).then(|| "a signed token".to_owned()))
    })
}

/// `RSA PRIVATE KEY`, after `-----BEGIN `: only capitals go before.
fn is_private_key(rest: &str) -> bool {
    let kind = rest.split_once("PRIVATE KEY").map(|(kind, _)| kind);
    kind.is_some_and(|kind| {
        kind.chars()
            .all(|one| one.is_ascii_uppercase() || one == ' ')
    })
}

/// `user:password@place`, after `://`.
fn has_password(address: &str) -> bool {
    let end = address.find(|one: char| one.is_whitespace() || "/\"'`<>".contains(one));
    let host = address
        .get(..end.unwrap_or(address.len()))
        .unwrap_or_default();
    let user = host
        .rsplit_once('@')
        .and_then(|(user, _)| user.split_once(':'));
    user.is_some_and(|(_, password)| !password.is_empty() && !password.starts_with(['$', '{']))
}

/// Whether a form begins somewhere in a word, and not in the middle of another one.
fn holds(word: &str, start: &str, least: usize) -> bool {
    word.match_indices(start).any(|(at, _)| {
        let before = word.get(..at).unwrap_or_default();
        let rest = word
            .get(at..)
            .and_then(|rest| rest.strip_prefix(start))
            .unwrap_or_default();
        !before.ends_with(|one: char| one.is_ascii_alphanumeric()) && long_enough(rest, least)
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
