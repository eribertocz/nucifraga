//! What has to agree between several keys. A value without its form is not looked at: it already has its error.

use std::net::IpAddr;

use toml::{Table, Value as Written};

use super::address::parts;
use super::{faults, find};
use crate::answer::Fault;
use crate::version::Version;

const ADDRESS: &str = "server.address";
const LISTEN: &str = "server.listen_address";
const CERTIFICATE: &str = "server.tls_certificate";
const KEY: &str = "server.tls_key";

pub(super) fn check(table: &Table) -> Vec<Fault> {
    let text = |name: &str| find(table, name).and_then(Written::as_str);
    let mut found = Vec::new();
    if text("identity.mode") == Some("local") {
        found.push(faults::later("identity.mode", "provider", Version(0, 11)));
    }
    let is_written = |name: &str| find(table, name).is_some();
    match (is_written(CERTIFICATE), is_written(KEY)) {
        (true, false) => found.push(faults::together(CERTIFICATE, KEY, "tls")),
        (false, true) => found.push(faults::together(KEY, CERTIFICATE, "tls")),
        _ => {}
    }
    // Without the key, it listens on the computer itself.
    let listens = text(LISTEN).and_then(|address| address.parse::<IpAddr>().ok());
    if listens.is_some_and(|address| !address.is_loopback()) {
        if !is_written(CERTIFICATE) {
            found.push(faults::together(LISTEN, CERTIFICATE, "http"));
        }
        let without_https = addresses(table)
            .into_iter()
            .filter(|(_, address)| parts(address).is_some_and(|parts| !parts.is_https));
        found.extend(without_https.map(|(name, _)| faults::together(&name, LISTEN, "http")));
    }
    found
}

/// Its own address and those of its providers, the two that may go without `https` on the computer itself (DEL-4.3).
fn addresses(table: &Table) -> Vec<(String, &str)> {
    let own = find(table, ADDRESS).and_then(Written::as_str);
    let mut addresses: Vec<(String, &str)> = own
        .map(|address| (ADDRESS.to_owned(), address))
        .into_iter()
        .collect();
    let issuers = find(table, "identity.issuers").and_then(Written::as_array);
    for (number, issuer) in (1_usize..).zip(issuers.into_iter().flatten()) {
        if let Some(address) = issuer.get("issuer").and_then(Written::as_str) {
            addresses.push((format!("identity.issuers[{number}].issuer"), address));
        }
    }
    addresses
}
