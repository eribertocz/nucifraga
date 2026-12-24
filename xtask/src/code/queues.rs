//! Every channel and every queue says its maximum when it is made (ENG-1.6).

use crate::finding::Finding;
use crate::source::{Source, Token, reads};

const UNBOUNDED: [&str; 2] = ["unbounded_channel", "unbounded"];
/// Structures that grow as they are filled, and are used to wait in.
const QUEUES: [&str; 3] = ["VecDeque", "LinkedList", "BinaryHeap"];

pub(crate) fn check_queues(sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        let tokens = source.product();
        for (at, token) in tokens.iter().enumerate() {
            let endless = UNBOUNDED.iter().any(|name| reads(&tokens, at, &[name]))
                && reads(&tokens, after_types(&tokens, at), &["("]);
            if endless || is_channel(&tokens, at) || is_queue(&tokens, at) {
                findings.push(Finding::new(
                    "ENG-1.6",
                    format!("{}:{}", source.path, token.line),
                    format!("`{}` is made without its maximum", token.text),
                ));
            }
        }
    }
    findings
}

/// `channel()` without a number, except `oneshot::channel()`, which holds one value.
fn is_channel(tokens: &[&Token], at: usize) -> bool {
    let of_one = at
        .checked_sub(2)
        .is_some_and(|before| reads(tokens, before, &["oneshot", "::"]));
    reads(tokens, at, &["channel"])
        && !of_one
        && reads(tokens, after_types(tokens, at), &["(", ")"])
}

/// `VecDeque::new()`; `VecDeque::with_capacity(MAXIMUM)` says it.
fn is_queue(tokens: &[&Token], at: usize) -> bool {
    let named = QUEUES.iter().any(|name| reads(tokens, at, &[name]));
    let after = after_types(tokens, at);
    named && (reads(tokens, after, &["::", "new"]) || reads(tokens, after, &["::", "default"]))
}

/// The position after a name and its types: `channel`, or `channel::<Order>`.
fn after_types(tokens: &[&Token], at: usize) -> usize {
    let after = at.saturating_add(1);
    if !reads(tokens, after, &["::", "<"]) {
        return after;
    }
    let mut depth: usize = 0;
    for (position, token) in tokens.iter().enumerate().skip(after).skip(1) {
        match token.text.as_str() {
            "<" => depth = depth.saturating_add(1),
            ">" => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 {
            return position.saturating_add(1);
        }
    }
    tokens.len()
}
