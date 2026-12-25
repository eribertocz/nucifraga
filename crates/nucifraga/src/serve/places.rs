//! How many connections there are files for (THR-4.5).

use std::net::SocketAddr;

use nucifraga_api::MOST_CONNECTIONS;
use tokio::net::TcpSocket;

/// What is left for the storage and the rest.
const SPARE: usize = 64;

/// How many places the door may have, of `MOST_CONNECTIONS`. The library of Rust does not say how many files the system lets a
/// process open, so it opens as many as it would need, or until it is refused, and closes them.
pub(super) fn places(listens: SocketAddr) -> usize {
    let open = || match listens {
        SocketAddr::V4(_) => TcpSocket::new_v4(),
        SocketAddr::V6(_) => TcpSocket::new_v6(),
    };
    let needed = MOST_CONNECTIONS.saturating_add(SPARE);
    let opened: Vec<TcpSocket> = (0..needed).map_while(|_| open().ok()).collect();
    // With one at least, somebody is told how it is.
    opened.len().saturating_sub(SPARE).max(1)
}
