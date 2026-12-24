//! The functions of a file: their name, their lines and what they receive.

use super::lexer::{Kind, Token, closing, is_only_for_tests, is_sign};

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

/// Whether it has `#[test]`, or another that ends so, and neither it nor its modules have a condition that may leave it
/// out. `#[cfg(test)]` is not one: the suite always fulfils it.
fn is_built_test(tokens: &[Token], keyword: usize) -> bool {
    let is_test = attributes_before(tokens, keyword).iter().any(|attribute| {
        let name = attribute
            .iter()
            .take_while(|token| !is_sign(token, "(") && !is_sign(token, "]"));
        name.last().is_some_and(|token| is_word(token, "test"))
    });
    let mut modules = tokens
        .iter()
        .enumerate()
        .take(keyword)
        .filter(|(_, token)| is_word(token, "mod"));
    let left_out = modules.any(|(at, _)| {
        let opens = at.saturating_add(2);
        let braces = tokens.get(opens).is_some_and(|token| is_sign(token, "{"));
        braces && closing(tokens, opens) > keyword && is_conditional(tokens, at)
    });
    is_test && !is_conditional(tokens, keyword) && !left_out
}

/// Whether an item, by the place of its `fn` or its `mod`, has a condition other than `#[cfg(test)]`.
pub(super) fn is_conditional(tokens: &[Token], keyword: usize) -> bool {
    attributes_before(tokens, keyword)
        .into_iter()
        .any(|attribute| {
            let has = |word: &str| attribute.iter().any(|token| is_word(token, word));
            (has("cfg") || has("cfg_attr")) && !is_only_for_tests(attribute)
        })
}

/// The attributes of the item whose `fn` or `mod` is here.
fn attributes_before(tokens: &[Token], keyword: usize) -> Vec<&[Token]> {
    let mut before = tokens.get(..keyword).unwrap_or_default();
    while let Some(last) = before.last() {
        let end = if is_word(last, "pub") || is_word(last, "async") {
            before.len().saturating_sub(1)
        } else if closes_visibility(before, last) {
            before
                .iter()
                .rposition(|token| is_sign(token, "("))
                .unwrap_or(0)
        } else {
            break;
        };
        before = before.get(..end).unwrap_or_default();
    }
    let mut attributes = Vec::new();
    while before.last().is_some_and(|token| is_sign(token, "]")) {
        let begins = before.iter().enumerate().rev().find(|(at, token)| {
            is_sign(token, "#") && closing(before, at.saturating_add(1)) == before.len()
        });
        let Some((begins, _)) = begins else { break };
        attributes.extend(before.get(begins..));
        before = before.get(..begins).unwrap_or_default();
    }
    attributes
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
