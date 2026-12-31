//! What has to agree between several keys. A value without its form is not looked at: it already has its error.

use std::collections::BTreeMap;
use std::net::IpAddr;

use toml::{Table, Value as Written};

use super::address::parts;
use super::document::Document;
use super::faults;
use super::forms::{Form, seconds};
use super::keys::{Admits, KEYS};
use super::names::{
    ADDRESS, ISSUERS, LISTEN_ADDRESS, MODE, MODELS, SESSIONS_IDLE, SESSIONS_LONGEST,
    TLS_CERTIFICATE, TLS_KEY,
};
use crate::answer::{Fault, Faults};
use crate::named::find;
use crate::version::Version;

pub(super) fn check(document: &Document, found: &mut Faults) {
    let table = &document.table;
    if text(table, MODE) == Some("local") {
        found.push(faults::later(
            document.position(MODE),
            MODE,
            "provider",
            Version(0, 11),
        ));
    }
    certificate(document, found);
    encryption(document, found);
    // By default they agree, and each default also agrees with every value of the other one.
    let times = [SESSIONS_IDLE, SESSIONS_LONGEST].map(|name| text(table, name).and_then(seconds));
    if let [Some(idle), Some(longest)] = times
        && idle > longest
    {
        found.push(together(
            document,
            SESSIONS_IDLE,
            SESSIONS_LONGEST,
            "sessions",
        ));
    }
    repeated(document, ISSUERS, "id", found);
    repeated(document, MODELS, "name", found);
    for (at, model) in items(table, MODELS) {
        let is_outside = model.get("outside").and_then(Written::as_bool) == Some(true);
        if is_outside && is_without_https(model, "address") {
            let [address, outside] = ["address", "outside"].map(|name| format!("{at}.{name}"));
            found.push(together(document, &address, &outside, "outside"));
        }
    }
}

/// The error is where the first one is.
fn together(document: &Document, at: &str, other: &str, reason: &str) -> Fault {
    faults::together(document.position(at), at, other, reason)
}

/// The certificate and its key are given together (CFG-2).
fn certificate(document: &Document, found: &mut Faults) {
    let table = &document.table;
    let is_written = |name: &str| find(table, name).is_some();
    match (is_written(TLS_CERTIFICATE), is_written(TLS_KEY)) {
        (true, false) => found.push(together(document, TLS_CERTIFICATE, TLS_KEY, "tls")),
        (false, true) => found.push(together(document, TLS_KEY, TLS_CERTIFICATE, "tls")),
        _ => {}
    }
}

/// Without a certificate or without `https` in its address or in that of a provider, it listens only on the computer
/// itself (DEL-4.3), as it does by default.
fn encryption(document: &Document, found: &mut Faults) {
    let table = &document.table;
    let listens = text(table, LISTEN_ADDRESS).and_then(|address| address.parse::<IpAddr>().ok());
    if listens.is_none_or(|address| address.is_loopback()) {
        return;
    }
    if find(table, TLS_CERTIFICATE).is_none() {
        found.push(together(document, LISTEN_ADDRESS, TLS_CERTIFICATE, "http"));
    }
    if text(table, ADDRESS).is_some_and(is_http) {
        found.push(together(document, ADDRESS, LISTEN_ADDRESS, "http"));
    }
    for (at, issuer) in items(table, ISSUERS) {
        if is_without_https(issuer, "issuer") {
            found.push(together(
                document,
                &format!("{at}.issuer"),
                LISTEN_ADDRESS,
                "http",
            ));
        }
    }
}

/// Of each thing of a list, the part that names it is its own.
fn repeated(document: &Document, list: &str, part: &str, found: &mut Faults) {
    let mut first: BTreeMap<&str, String> = BTreeMap::new();
    for (at, item) in items(&document.table, list) {
        let name = item.get(part).filter(|name| Form::Name.admits(name));
        let Some(name) = name.and_then(Written::as_str) else {
            continue;
        };
        let at = format!("{at}.{part}");
        if let Some(other) = first.get(name) {
            found.push(together(document, &at, other, "repeated"));
        } else {
            first.insert(name, at);
        }
    }
}

/// The value of a key, if it has its form.
pub(super) fn right<'a>(table: &'a Table, name: &str) -> Option<&'a Written> {
    let key = KEYS.iter().find(|key| key.name == name)?;
    let value = find(table, name)?;
    match key.admits {
        Admits::Value(form) if form.admits(value) => Some(value),
        _ => None,
    }
}

/// The text of a key, if it has its form.
fn text<'a>(table: &'a Table, name: &str) -> Option<&'a str> {
    right(table, name)?.as_str()
}

/// The things of a list, each one with its name.
fn items<'a>(table: &'a Table, list: &str) -> impl Iterator<Item = (String, &'a Written)> {
    let items = find(table, list).and_then(Written::as_array);
    let numbered = (1_usize..).zip(items.into_iter().flatten());
    numbered.map(move |(number, item)| (format!("{list}[{number}]"), item))
}

fn is_without_https(item: &Written, part: &str) -> bool {
    item.get(part)
        .and_then(Written::as_str)
        .is_some_and(is_http)
}

fn is_http(address: &str) -> bool {
    parts(address).is_some_and(|parts| !parts.is_https)
}
