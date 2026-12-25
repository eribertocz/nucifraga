//! The door of HTTP (API-1). It translates what arrives and what is answered, and decides nothing: whether Nucifraga is ready
//! and what a person reads, it is told.
//!
//! Whoever connects is of nobody trusted. What they send has limits of size, of time and of number, and each limit is looked
//! at before what it limits is kept.

mod answer;
mod ask;
mod certificate;
mod connections;
mod pace;
mod receive;
mod routes;
mod trace;

#[cfg(any(test, feature = "doubles"))]
pub mod doubles;

use std::pin::Pin;
use std::sync::Arc;

use nucifraga_contracts::{Code, Identifier};
use nucifraga_ports::Randomness;
use tokio::sync::watch;

pub use ask::{Asked, Encryption, ask};
pub use certificate::{Certificate, CertificateFault};
pub use connections::{MOST_CONNECTIONS, Phase, serve};
pub use receive::LARGEST_BODY;

/// What the door needs of the others.
pub struct Door {
    /// With what it proves who it is, which may be changed for another one while it serves. Without it, nothing that it says
    /// is encrypted, so it listens only on the computer itself (DEL-4.3).
    pub certificate: Option<watch::Receiver<Certificate>>,
    /// How many connections it lets in at once: `MOST_CONNECTIONS`, or fewer if there are not files for them.
    pub places: usize,
    /// Whoever knows whether Nucifraga is ready.
    pub readiness: Arc<dyn Readiness>,
    /// Whoever has the texts.
    pub texts: Arc<dyn Texts>,
    /// Told each time that the system refuses to let somebody in, which is tried again at once: it may be many times.
    pub crowded: Box<dyn Fn() + Send + Sync>,
    /// For the identifier of each request.
    pub randomness: Box<dyn Randomness>,
}

/// Knows whether Nucifraga can serve now.
pub trait Readiness: Send + Sync {
    /// Whether it can. It answers in less time than a check of health waits.
    fn is_ready(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>>;
}

/// Has what a person reads (ENG-1.10).
pub trait Texts: Send + Sync {
    /// The three parts of an error (ERR-1.3) in a request. `languages` is the head `Accept-Language`, as it came. Nothing, if
    /// there is no such text, which is a mistake of the program.
    fn told(&self, code: Code, request: &Identifier, languages: Option<&str>) -> Option<Told>;
}

/// The three parts of an error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Told {
    /// What happened.
    pub message: String,
    /// What did not.
    pub did_not_happen: String,
    /// What the person can do.
    pub what_to_do: String,
}

#[cfg(test)]
mod tests;
