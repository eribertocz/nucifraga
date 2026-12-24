//! Each library that is delivered is named by one crate, which the order says (ARC-2.3).

use super::Member;
use super::order::Order;
use crate::finding::Finding;
use crate::source::{Kind, Source, Token, reads};

const RULE: &str = "ARC-2.3";
const LIST: &str = "architecture/order.toml";

pub(crate) fn check_libraries(
    order: &Order,
    members: &[Member],
    sources: &[Source],
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for library in &order.library {
        let twice = order
            .library
            .iter()
            .filter(|one| one.name == library.name)
            .count()
            > 1;
        if twice || order.shared.iter().any(|one| one.library == library.name) {
            findings.push(Finding::new(
                RULE,
                LIST,
                format!("`{}` is in it twice", library.name),
            ));
        }
    }
    for member in members.iter().filter(|member| !member.is_tool()) {
        let Some(layer) = order.layer_of(&member.name) else {
            continue;
        };
        let delivered = member
            .dependencies
            .iter()
            .filter(|one| one.source.is_some() && !one.is_only_for_tests());
        for library in delivered.filter(|one| !order.lets(&member.name, layer, &one.name)) {
            let reason = format!("it names `{}`, and {LIST} does not say it", library.name);
            findings.push(Finding::new(RULE, &member.name, reason));
        }
        let names = member
            .dependencies
            .iter()
            .filter(|one| one.source.is_some());
        let names: Vec<String> = names.map(|one| one.name.replace('-', "_")).collect();
        for source in sources
            .iter()
            .filter(|one| one.owner() == Some(member.name.as_str()))
        {
            findings.extend(given_away(source, &names));
        }
    }
    findings.extend(check_only(order, sources));
    findings
}

/// `pub use library`: another crate would use it without naming it.
fn given_away(source: &Source, names: &[String]) -> Vec<Finding> {
    let tokens: Vec<&Token> = source.tokens.iter().collect();
    let mut findings = Vec::new();
    for (at, token) in tokens.iter().enumerate() {
        if !(reads(&tokens, at, &["pub", "use"]) || reads(&tokens, at, &["pub", "extern", "crate"]))
        {
            continue;
        }
        let statement = tokens.iter().skip(at).take_while(|token| token.text != ";");
        let library = statement
            .filter(|token| token.kind == Kind::Word)
            .find(|token| names.contains(&token.text));
        if let Some(library) = library {
            findings.push(Finding::new(
                RULE,
                format!("{}:{}", source.path, token.line),
                format!(
                    "it gives `{}` to the other crates: give a type of ours",
                    library.text
                ),
            ));
        }
    }
    findings
}

/// The part of a shared library that a crate may name.
fn check_only(order: &Order, sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for shared in &order.shared {
        let library = shared.library.replace('-', "_");
        for (owner, module) in &shared.only {
            for source in sources.iter().filter(|one| one.owner() == Some(owner)) {
                let tokens: Vec<&Token> = source.tokens.iter().collect();
                for (at, token) in tokens.iter().enumerate() {
                    let named = reads(&tokens, at, &[&library]);
                    if named && !reads(&tokens, at, &[&library, "::", module]) {
                        findings.push(Finding::new(
                            RULE,
                            format!("{}:{}", source.path, token.line),
                            format!(
                                "of `{library}` this crate may name only `{library}::{module}`"
                            ),
                        ));
                    }
                }
            }
        }
    }
    findings
}
