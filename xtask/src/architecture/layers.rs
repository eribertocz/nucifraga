//! What the code of a layer may not say (ARC-2.2, ARC-2.6).

use super::order::Order;
use crate::finding::Finding;
use crate::source::{Source, reads};

/// The last layer without input, output, clock or randomness.
const LAST_PURE_LAYER: u8 = 6;
/// The last layer that names no module of the platform.
const LAST_LAYER_WITHOUT_MODULES: u8 = 7;

const MODULES: [&str; 5] = ["accipiter", "ceyx", "menura", "mergus", "ornis"];

/// What reaches outside: files, network, environment, processes, screen, clock and randomness.
const OUTSIDE: [&[&str]; 24] = [
    &["std", "::", "fs"],
    &["std", "::", "net"],
    &["std", "::", "env"],
    &["std", "::", "process"],
    &["std", "::", "thread"],
    &["std", "::", "os"],
    &["File", "::"],
    &["TcpStream"],
    &["TcpListener"],
    &["UdpSocket"],
    &["stdin"],
    &["stdout"],
    &["stderr"],
    &["print", "!"],
    &["println", "!"],
    &["eprint", "!"],
    &["eprintln", "!"],
    &["dbg", "!"],
    &["SystemTime"],
    &["Instant"],
    &["::", "now"],
    &["::", "rand"],
    &["RandomState"],
    &["::", "new_v4"],
];

/// The names of `std` that reach outside, when they are brought together: `use std::{fs, io}`.
const OUTSIDE_OF_STD: [&str; 6] = ["fs", "net", "env", "process", "thread", "os"];

pub(crate) fn check_purity(order: &Order, sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in up_to(order, sources, LAST_PURE_LAYER) {
        let tokens = source.product();
        for (at, token) in tokens.iter().enumerate() {
            let call = OUTSIDE.iter().find(|call| reads(&tokens, at, call));
            let named = call.map(|call| call.concat());
            let grouped = || {
                let group = brought_together(&tokens, at)?;
                Some(format!("std::{group}"))
            };
            if let Some(name) = named.or_else(grouped) {
                findings.push(Finding::new(
                    "ARC-2.2",
                    format!("{}:{}", source.path, token.line),
                    format!("`{name}` reaches outside: in this layer it enters by a port"),
                ));
            }
        }
    }
    findings
}

/// The first forbidden name inside the braces of a `std::{…}` that begins here.
fn brought_together(tokens: &[&crate::source::Token], at: usize) -> Option<String> {
    if !reads(tokens, at, &["std", "::", "{"]) {
        return None;
    }
    let mut depth: usize = 0;
    let mut previous = "";
    for token in tokens.iter().skip(at).skip(2) {
        let text = token.text.as_str();
        if depth == 1 && matches!(previous, "{" | ",") && OUTSIDE_OF_STD.contains(&text) {
            return Some(text.to_owned());
        }
        match text {
            "{" => depth = depth.saturating_add(1),
            "}" => depth = depth.saturating_sub(1),
            _ => {}
        }
        if depth == 0 {
            return None;
        }
        previous = text;
    }
    None
}

pub(crate) fn check_module_names(order: &Order, sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in up_to(order, sources, LAST_LAYER_WITHOUT_MODULES) {
        for token in source.product() {
            let text = token.text.to_lowercase();
            if let Some(module) = MODULES.iter().find(|module| text.contains(**module)) {
                findings.push(Finding::new(
                    "ARC-2.6",
                    format!("{}:{}", source.path, token.line),
                    format!("below the adapters no code names a module, and this names `{module}`"),
                ));
            }
        }
    }
    findings
}

fn up_to<'a>(
    order: &'a Order,
    sources: &'a [Source],
    last: u8,
) -> impl Iterator<Item = &'a Source> {
    sources.iter().filter(move |source| {
        let layer = source.owner().and_then(|owner| order.layer_of(owner));
        layer.is_some_and(|layer| layer <= last)
    })
}
