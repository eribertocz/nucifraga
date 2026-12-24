//! The name of a branch says what it changes (FLU-3.2).

use crate::finding::Finding;

/// What a branch is for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Branch {
    Main,
    /// `spec/<topic>`
    Specification,
    /// `issue-<number>-<name>`
    Issue(u64),
    Other(String),
}

impl Branch {
    /// The branch where this computer is.
    pub(crate) fn of_here(name: &str) -> Self {
        if name == "main" {
            Self::Main
        } else {
            Self::of_change(name)
        }
    }

    /// The branch of a change. The main one is never sent as a change, so here its name is not a good one.
    pub(crate) fn of_change(name: &str) -> Self {
        let issue = name
            .strip_prefix("issue-")
            .and_then(|rest| rest.split_once('-'));
        if name.strip_prefix("spec/").is_some_and(is_simple) {
            Self::Specification
        } else if let Some((number, title)) = issue
            && is_simple(title)
            && !number.starts_with('0')
            && let Ok(number) = number.parse()
        {
            Self::Issue(number)
        } else {
            Self::Other(name.to_owned())
        }
    }
}

/// Words in lower case joined by hyphens, as an address writes them.
fn is_simple(name: &str) -> bool {
    let of_word = |one: char| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '.';
    name.split('-')
        .all(|word| !word.is_empty() && word.chars().all(of_word))
}

pub(crate) fn check_branch(branch: &Branch) -> Option<Finding> {
    let Branch::Other(name) = branch else {
        return None;
    };
    let reason = "a branch is `spec/<topic>` or `issue-<number>-<name>`";
    Some(Finding::new("FLU-3.2", name, reason))
}
