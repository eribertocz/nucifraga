//! Addresses of the network.

use std::net::Ipv6Addr;

/// What an address says, once it is known that it has its form.
pub(super) struct Parts<'a> {
    pub(super) is_https: bool,
    pub(super) host: &'a str,
    pub(super) has_port: bool,
    pub(super) path: &'a str,
}

/// Reads `http` or `https`, a host, a port if there is one and a path. A person, a password, a question or a fragment
/// have no place in it.
pub(super) fn parts(address: &str) -> Option<Parts<'_>> {
    let (is_https, rest) = match address.split_once("://")? {
        ("https", rest) => (true, rest),
        ("http", rest) => (false, rest),
        _ => return None,
    };
    let start = rest.find('/').unwrap_or(rest.len());
    let (place, path) = rest.split_at_checked(start)?;
    let (host, port) = if place.starts_with('[') {
        let (host, after) = place.split_at_checked(place.find(']')?.saturating_add(1))?;
        let port = match after {
            "" => None,
            after => Some(after.strip_prefix(':')?),
        };
        (host, port)
    } else {
        match place.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (place, None),
        }
    };
    let whole = is_host(host) && port.is_none_or(is_port) && path.chars().all(is_of_a_path);
    whole.then_some(Parts {
        is_https,
        host,
        has_port: port.is_some(),
        path,
    })
}

fn is_host(host: &str) -> bool {
    if let Some(inside) = host.strip_prefix('[') {
        let address = inside.strip_suffix(']').unwrap_or_default();
        return address.parse::<Ipv6Addr>().is_ok();
    }
    let is_letter = |one: char| one.is_ascii_alphanumeric() || matches!(one, '-' | '_');
    host.split('.')
        .all(|name| !name.is_empty() && name.chars().all(is_letter))
}

fn is_port(port: &str) -> bool {
    let is_number = port.chars().all(|one| one.is_ascii_digit());
    is_number && port.parse::<u16>().is_ok_and(|port| port > 0)
}

fn is_of_a_path(one: char) -> bool {
    one.is_ascii_graphic() && !matches!(one, '?' | '#' | '@' | '\\')
}
