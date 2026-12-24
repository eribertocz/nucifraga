//! What goes inside the tables of the keys (CFG-3.1).

use super::files::Content;
use super::forms::{Address, Form};
use super::keys::{Admits, Need};

/// One of the things inside a table.
#[derive(Debug)]
pub struct Part {
    /// Its name inside the table.
    pub name: &'static str,
    /// What happens if it is not written.
    pub need: Need,
    /// What may be written.
    pub admits: Admits,
}

const fn part(name: &'static str, need: Need, admits: Admits) -> Part {
    Part { name, need, admits }
}

const NAME: Admits = Admits::Value(Form::Name);
const PRICE: Admits = Admits::Value(Form::Price);
pub(super) const FOLDER: Admits = Admits::Value(Form::Folder);
pub(super) const ANY_ADDRESS: Admits = Admits::Value(Form::Address(Address::Any));
const SECRET: Admits = Admits::Secret(Content::Secret);

/// What is inside a secret.
pub(super) const FILE: &[Part] = &[part("file", Need::Always, NAME)];

pub(super) const MODULE: &[Part] = &[part("address", Need::Always, ANY_ADDRESS)];
pub(super) const MERGUS: &[Part] = &[
    part("address", Need::Always, ANY_ADDRESS),
    part("token", Need::Never, SECRET),
];

pub(super) const OUTSIDE_COPY: &[Part] = &[
    part("path", Need::Never, FOLDER),
    part("s3", Need::Never, Admits::Table(S3)),
];
const S3: &[Part] = &[
    part("bucket", Need::Always, NAME),
    part("prefix", Need::Never, NAME),
    part("region", Need::Always, NAME),
    part("endpoint", Need::Never, ANY_ADDRESS),
    part("access_key_id", Need::Always, SECRET),
    part("secret_access_key", Need::Always, SECRET),
];

pub(super) const ISSUER: &[Part] = &[
    part("id", Need::Always, NAME),
    part(
        "issuer",
        Need::Always,
        Admits::Value(Form::Address(Address::Issuer)),
    ),
    part("client_id", Need::Always, NAME),
    part("client_secret", Need::Always, SECRET),
    part("change_client_id", Need::With("change_client_secret"), NAME),
    part(
        "change_client_secret",
        Need::With("change_client_id"),
        SECRET,
    ),
    part(
        "prepare_client_id",
        Need::With("prepare_client_secret"),
        NAME,
    ),
    part(
        "prepare_client_secret",
        Need::With("prepare_client_id"),
        SECRET,
    ),
    part(
        "mandate_client_id",
        Need::With("mandate_client_secret"),
        NAME,
    ),
    part(
        "mandate_client_secret",
        Need::With("mandate_client_id"),
        SECRET,
    ),
    part(
        "machine_client_id",
        Need::With("machine_client_secret"),
        NAME,
    ),
    part(
        "machine_client_secret",
        Need::With("machine_client_id"),
        SECRET,
    ),
    part("groups_claim", Need::Never, NAME),
    part("scopes", Need::Never, Admits::Value(Form::Names)),
    part(
        "acting",
        Need::Never,
        Admits::Value(Form::OneOf(&["auto", "exchange", "resource"])),
    ),
];

/// The names that `identity.role_mapping` gives to the groups.
pub(super) const ROLES: Form = Form::OneOf(&[
    "reader",
    "author",
    "administrator",
    "auditor",
    "reader-auditor",
    "author-auditor",
    "administrator-auditor",
]);

pub(super) const MODEL: &[Part] = &[
    part("name", Need::Always, NAME),
    part("address", Need::Always, ANY_ADDRESS),
    part(
        "format",
        Need::Always,
        Admits::Value(Form::OneOf(&["chat-completions", "messages"])),
    ),
    part("key", Need::Never, SECRET),
    part("outside", Need::Always, Admits::Value(Form::Truth)),
    part(
        "price",
        Need::Never,
        Admits::Table(&[
            part("currency", Need::Always, Admits::Value(Form::Currency)),
            part("input_per_million", Need::Always, PRICE),
            part("output_per_million", Need::Always, PRICE),
        ]),
    ),
];

pub(super) const MONEY: &[Part] = &[
    part("currency", Need::Always, Admits::Value(Form::Currency)),
    part("amount", Need::Always, Admits::Value(Form::Amount)),
];
