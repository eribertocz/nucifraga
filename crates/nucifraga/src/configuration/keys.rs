//! Every key of the configuration: this is the table of CFG-2, with the versions of TXT-4.1.

use super::files::Content;
use super::forms::{Address, Form};
use super::parts::{ANY_ADDRESS, FOLDER, ISSUER, MERGUS, MODEL, MODULE, MONEY, OUTSIDE_COPY, Part};
use crate::version::Version;

/// A key that has its own row in the table.
#[derive(Debug)]
pub struct Key {
    /// Its whole name, with that of its table.
    pub name: &'static str,
    /// The first version in which it has effect.
    pub since: Version,
    /// What happens if it is not written.
    pub need: Need,
    /// What may be written.
    pub admits: Admits,
}

/// What happens if a key is not written.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Need {
    /// It is an error.
    Always,
    /// It is an error, except in the mode `local`.
    InProvider,
    /// It is an error if there is a model.
    WithModels,
    /// It is an error if this other part of the same table is written.
    With(&'static str),
    /// This is as if it were written.
    Default(&'static str),
    /// Nothing.
    Never,
}

/// What may be written in a key, or in a part of its table.
#[derive(Clone, Copy, Debug)]
pub enum Admits {
    /// A value of a form.
    Value(Form),
    /// The path of a file, as a text.
    File(Content),
    /// `{ file = "path" }`: what goes in the file is a secret (CFG-1.1).
    Secret(Content),
    /// For each group, one of the roles.
    Roles,
    /// A table with these parts.
    Table(&'static [Part]),
    /// A table with exactly one of these parts.
    OneOf(&'static [Part]),
    /// One or more tables, each with these parts.
    Tables(&'static [Part]),
}

const fn key(name: &'static str, since: Version, need: Need, admits: Admits) -> Key {
    Key {
        name,
        since,
        need,
        admits,
    }
}

/// All of them, in the order of the table.
pub const KEYS: &[Key] = &[
    key(
        "server.address",
        Version(0, 1),
        Need::Always,
        Admits::Value(Form::Address(Address::Own)),
    ),
    key(
        "server.previous_address",
        Version(0, 3),
        Need::Never,
        Admits::Value(Form::Address(Address::Https)),
    ),
    key(
        "server.listen_address",
        Version(0, 1),
        Need::Default("127.0.0.1"),
        Admits::Value(Form::IpAddress),
    ),
    key(
        "server.listen_port",
        Version(0, 1),
        Need::Default("47403"),
        Admits::Value(Form::Number(1, 65_535)),
    ),
    key(
        "server.tls_certificate",
        Version(0, 1),
        Need::Never,
        Admits::File(Content::Certificates),
    ),
    key(
        "server.tls_key",
        Version(0, 1),
        Need::Never,
        Admits::File(Content::PrivateKey),
    ),
    key(
        "server.tls_trust_bundle",
        Version(0, 2),
        Need::Never,
        Admits::File(Content::Certificates),
    ),
    key("storage.path", Version(0, 1), Need::Always, FOLDER),
    key(
        "storage.key",
        Version(0, 1),
        Need::Always,
        Admits::Secret(Content::Key),
    ),
    key(
        "audit.signing_key",
        Version(0, 2),
        Need::Always,
        Admits::Secret(Content::Key),
    ),
    key(
        "audit.previous_signing_key",
        Version(0, 2),
        Need::Never,
        Admits::Secret(Content::Key),
    ),
    key(
        "language",
        Version(0, 1),
        Need::Never,
        Admits::Value(Form::OneOf(&["es", "en"])),
    ),
    key(
        "time_zone",
        Version(0, 4),
        Need::Default("UTC"),
        Admits::Value(Form::Zone),
    ),
    key(
        "limits.money_per_month",
        Version(0, 7),
        Need::Never,
        Admits::Table(MONEY),
    ),
    key(
        "identity.mode",
        Version(0, 3),
        Need::Default("provider"),
        Admits::Value(Form::OneOf(&["provider", "local"])),
    ),
    key(
        "identity.issuers",
        Version(0, 3),
        Need::InProvider,
        Admits::Tables(ISSUER),
    ),
    key(
        "identity.role_mapping",
        Version(0, 3),
        Need::Never,
        Admits::Roles,
    ),
    key(
        "modules.accipiter",
        Version(0, 6),
        Need::Never,
        Admits::Table(MODULE),
    ),
    key(
        "modules.ceyx",
        Version(0, 13),
        Need::Never,
        Admits::Table(MODULE),
    ),
    key(
        "modules.mergus",
        Version(0, 11),
        Need::Never,
        Admits::Table(MERGUS),
    ),
    key(
        "modules.ornis",
        Version(0, 18),
        Need::Never,
        Admits::Table(MODULE),
    ),
    key(
        "modules.menura_project",
        Version(0, 12),
        Need::Never,
        FOLDER,
    ),
    key("models", Version(0, 7), Need::Never, Admits::Tables(MODEL)),
    key(
        "network.proxy",
        Version(0, 2),
        Need::Never,
        Admits::Value(Form::Address(Address::Https)),
    ),
    key(
        "mcp.enabled",
        Version(0, 21),
        Need::Default("false"),
        Admits::Value(Form::Truth),
    ),
    key(
        "sessions.idle",
        Version(0, 3),
        Need::Default("30m"),
        Admits::Value(Form::Span("5m", "8h")),
    ),
    key(
        "sessions.longest",
        Version(0, 3),
        Need::Default("12h"),
        Admits::Value(Form::Span("1h", "24h")),
    ),
    key(
        "retention.conversations",
        Version(0, 8),
        Need::Default("180d"),
        Admits::Value(Form::Span("30d", "1095d")),
    ),
    key(
        "retention.evidence",
        Version(0, 6),
        Need::Default("30d"),
        Admits::Value(Form::Span("1d", "400d")),
    ),
    key(
        "retention.record",
        Version(0, 2),
        Need::Default("400d"),
        Admits::Value(Form::Span("90d", "3650d")),
    ),
    key(
        "retention.backups",
        Version(0, 2),
        Need::Default("400d"),
        Admits::Value(Form::Span("1d", "3650d")),
    ),
    key(
        "notices.per_day",
        Version(0, 16),
        Need::Default("3"),
        Admits::Value(Form::Number(0, 10)),
    ),
    key(
        "limits.tokens_per_day",
        Version(0, 7),
        Need::WithModels,
        Admits::Value(Form::Number(1_000, i64::MAX)),
    ),
    key(
        "limits.missions_per_person",
        Version(0, 4),
        Need::Default("3"),
        Admits::Value(Form::Number(1, 20)),
    ),
    key(
        "limits.missions_per_replica",
        Version(0, 4),
        Need::Default("50"),
        Admits::Value(Form::Number(1, 500)),
    ),
    key(
        "audit.outside_copy",
        Version(0, 2),
        Need::Never,
        Admits::OneOf(OUTSIDE_COPY),
    ),
    key(
        "telemetry.otlp_endpoint",
        Version(0, 2),
        Need::Never,
        ANY_ADDRESS,
    ),
    // No rule gives the names of what goes inside, so until one does each of them is unknown (CFG-3.1).
    key(
        "limits.kinds",
        Version(0, 4),
        Need::Never,
        Admits::Table(&[]),
    ),
];
