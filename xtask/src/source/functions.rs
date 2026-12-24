//! The functions of a file: their name, their lines and what they receive.

use super::lexer::{Kind, Token, closing, is_sign};

/// A function that is written in a file.
pub(crate) struct Function<'a> {
    pub(crate) name: &'a str,
    pub(crate) line: usize,
    /// From its first line to the one that closes its braces.
    pub(crate) lines: usize,
    pub(crate) parameters: &'a [Token],
    /// Whether another file may call it: by its own word, or by that of its trait.
    pub(crate) public: bool,
    pub(crate) test: bool,
    /// Whether the suite runs it as a test.
    pub(crate) proves: bool,
}

/// What may be between `pub` and `fn`.
const MODIFIERS: [&str; 4] = ["const", "async", "unsafe", "extern"];

pub(crate) fn find(tokens: &[Token]) -> Vec<Function<'_>> {
    let traits = public_traits(tokens);
    let mut functions = Vec::new();
    for (at, pair) in tokens.windows(2).enumerate() {
        let [keyword, name] = pair else { continue };
        if !is_word(keyword, "fn") || name.kind != Kind::Word {
            continue;
        }
        let opens = after_generics(tokens, at.saturating_add(2));
        let after = closing(tokens, opens);
        let end = body_end(tokens, after);
        let last = tokens
            .get(end.saturating_sub(1))
            .map_or(keyword.line, |token| token.line);
        functions.push(Function {
            name: &name.text,
            line: keyword.line,
            lines: last.saturating_sub(keyword.line).saturating_add(1),
            parameters: tokens.get(opens..after).unwrap_or_default(),
            public: is_public(tokens, at) || traits.iter().any(|range| range.contains(&at)),
            test: keyword.test,
            proves: is_built_test(tokens, at),
        });
    }
    functions
}

fn is_word(token: &Token, word: &str) -> bool {
    token.kind == Kind::Word && token.text == word
}

fn position(tokens: &[Token], from: usize, sign: &str) -> Option<usize> {
    let rest = tokens.get(from..)?;
    Some(from.saturating_add(rest.iter().position(|token| is_sign(token, sign))?))
}

/// The position after `<…>`, if it begins here. What a type of function gives, `->`, closes nothing.
fn after_generics(tokens: &[Token], from: usize) -> usize {
    if !tokens.get(from).is_some_and(|token| is_sign(token, "<")) {
        return from;
    }
    let mut depth: usize = 0;
    for (at, token) in tokens.iter().enumerate().skip(from) {
        if is_sign(token, "<") {
            depth = depth.saturating_add(1);
        } else if is_sign(token, ">") {
            depth = depth.saturating_sub(1);
        }
        if depth == 0 {
            return at.saturating_add(1);
        }
    }
    tokens.len()
}

/// The position after the body, or after the `;` of a function that has none. The `;` of `[u8; 32]` is not of them.
fn body_end(tokens: &[Token], mut from: usize) -> usize {
    while let Some(token) = tokens.get(from) {
        if is_sign(token, "{") {
            return closing(tokens, from);
        }
        if is_sign(token, "[") || is_sign(token, "(") {
            from = closing(tokens, from);
            continue;
        }
        from = from.saturating_add(1);
        if is_sign(token, ";") {
            return from;
        }
    }
    tokens.len()
}

/// Whether it has `#[test]`, or another that ends so, and no condition that may leave it out.
fn is_built_test(tokens: &[Token], keyword: usize) -> bool {
    let mut before = tokens.get(..keyword).unwrap_or_default();
    while let [rest @ .., last] = before
        && is_word(last, "async")
    {
        before = rest;
    }
    let (mut is_test, mut is_conditional) = (false, false);
    while before.last().is_some_and(|token| is_sign(token, "]")) {
        let opens = before.iter().enumerate().rev().find(|(at, token)| {
            is_sign(token, "#") && closing(before, at.saturating_add(1)) == before.len()
        });
        let Some((begins, _)) = opens else { break };
        let attribute = before.get(begins..).unwrap_or_default();
        let name = attribute
            .iter()
            .take_while(|token| !is_sign(token, "(") && !is_sign(token, "]"));
        is_test |= name.last().is_some_and(|token| is_word(token, "test"));
        is_conditional |= attribute
            .iter()
            .any(|token| is_word(token, "cfg") || is_word(token, "cfg_attr"));
        before = before.get(..begins).unwrap_or_default();
    }
    is_test && !is_conditional
}

fn is_public(tokens: &[Token], keyword: usize) -> bool {
    let before = tokens.get(..keyword).unwrap_or_default();
    before
        .iter()
        .rev()
        .find(|token| token.kind != Kind::Text && !MODIFIERS.contains(&token.text.as_str()))
        .is_some_and(|token| is_word(token, "pub") || closes_visibility(before, token))
}

/// Whether this sign is the last one of `pub(crate)` or another of its kind.
fn closes_visibility(before: &[Token], token: &Token) -> bool {
    is_sign(token, ")")
        && before
            .iter()
            .rev()
            .skip_while(|other| !is_sign(other, "("))
            .nth(1)
            .is_some_and(|other| is_word(other, "pub"))
}

fn public_traits(tokens: &[Token]) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        if is_word(token, "trait")
            && is_public(tokens, at)
            && let Some(opens) = position(tokens, at, "{")
        {
            ranges.push(opens..closing(tokens, opens));
        }
    }
    ranges
}
