//! The names of the keys that more than one place of the code uses.

pub(crate) const ADDRESS: &str = "server.address";
pub(super) const LISTEN_ADDRESS: &str = "server.listen_address";
pub(crate) const LISTEN_PORT: &str = "server.listen_port";
pub(super) const TLS_CERTIFICATE: &str = "server.tls_certificate";
pub(super) const TLS_KEY: &str = "server.tls_key";
pub(crate) const STORAGE_PATH: &str = "storage.path";
pub(crate) const STORAGE_KEY: &str = "storage.key";
pub(super) const SIGNING_KEY: &str = "audit.signing_key";
pub(super) const PREVIOUS_SIGNING_KEY: &str = "audit.previous_signing_key";
pub(super) const LANGUAGE: &str = "language";
pub(super) const TIME_ZONE: &str = "time_zone";
pub(super) const MODE: &str = "identity.mode";
pub(super) const ISSUERS: &str = "identity.issuers";
pub(super) const MODELS: &str = "models";
pub(super) const SESSIONS_IDLE: &str = "sessions.idle";
pub(super) const SESSIONS_LONGEST: &str = "sessions.longest";
pub(super) const OUTSIDE_COPY: &str = "audit.outside_copy";
