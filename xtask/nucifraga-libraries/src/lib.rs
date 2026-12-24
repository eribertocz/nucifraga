//! Every library of the workspace, named once: see the reason in `Cargo.toml`.

use aws_lc_rs as _;
use axum as _;
use bigdecimal as _;
use hyper as _;
use hyper_rustls as _;
use hyper_util as _;
use icu_normalizer as _;
use jiff as _;
use rustls as _;
use serde as _;
use serde_json as _;
use tokio as _;
use tokio_rustls as _;
use toml as _;
use tracing as _;
use unicode_security as _;
use uuid as _;
use zeroize as _;

#[cfg(test)]
mod tests {
    use jsonschema as _;
    use loom as _;
    use proptest as _;
}
