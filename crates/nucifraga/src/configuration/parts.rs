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
    pub admitted: Admitted,
}

/// What may be written in a part, with the words that say it: one never goes without the other (TXT-4.1).
#[derive(Clone, Copy, Debug)]
pub struct Admitted {
    /// The key of its text.
    pub words: &'static str,
    /// What it admits.
    pub admits: Admits,
}

const fn part(name: &'static str, need: Need, admitted: Admitted) -> Part {
    Part {
        name,
        need,
        admitted,
    }
}

const fn admitted(words: &'static str, admits: Admits) -> Admitted {
    Admitted { words, admits }
}

const fn value(words: &'static str, form: Form) -> Admitted {
    admitted(words, Admits::Value(form))
}

const TEXT: Admitted = value("inside.text", Form::Name);
const TEXTS: Admitted = value("inside.texts", Form::Names);
const TRUTH: Admitted = value("inside.truth", Form::Truth);
const ADDRESS: Admitted = value("inside.address", Form::Address(Address::Any));
const ISSUER_ADDRESS: Admitted = value("inside.issuer", Form::Address(Address::Issuer));
const FOLDER: Admitted = value("inside.folder", Form::Path);
const FILE: Admitted = value("inside.file", Form::Path);
const SECRET: Admitted = admitted("inside.secret", Admits::Secret(Content::Secret));
const CURRENCY: Admitted = value("inside.currency", Form::Currency);
const PRICE: Admitted = value("inside.price", Form::Price);
const AMOUNT: Admitted = value("inside.amount", Form::Amount);
const ACTING: Admitted = value(
    "inside.acting",
    Form::OneOf(&["auto", "exchange", "resource"]),
);
const FORMAT: Admitted = value(
    "inside.format",
    Form::OneOf(&["chat-completions", "messages"]),
);

/// What `identity.role_mapping` gives to a group.
pub(super) const ROLE: Admitted = value(
    "inside.role",
    Form::OneOf(&[
        "reader",
        "author",
        "administrator",
        "auditor",
        "reader-auditor",
        "author-auditor",
        "administrator-auditor",
    ]),
);

/// What is inside a secret.
pub const SECRET_FILE: &[Part] = &[part("file", Need::Always, FILE)];

pub(super) const MODULE: &[Part] = &[part("address", Need::Always, ADDRESS)];
pub(super) const MERGUS: &[Part] = &[
    part("address", Need::Always, ADDRESS),
    part("token", Need::Never, SECRET),
];

pub(super) const OUTSIDE_COPY: &[Part] = &[
    part("path", Need::Never, FOLDER),
    part(
        "s3",
        Need::Never,
        admitted("inside.object-store", Admits::Table(S3)),
    ),
];
const S3: &[Part] = &[
    part("bucket", Need::Always, TEXT),
    part("prefix", Need::Never, TEXT),
    part("region", Need::Always, TEXT),
    part("endpoint", Need::Never, ADDRESS),
    part("access_key_id", Need::Always, SECRET),
    part("secret_access_key", Need::Always, SECRET),
];

pub(super) const ISSUER: &[Part] = &[
    part("id", Need::Always, TEXT),
    part("issuer", Need::Always, ISSUER_ADDRESS),
    part("client_id", Need::Always, TEXT),
    part("client_secret", Need::Always, SECRET),
    part("change_client_id", Need::With("change_client_secret"), TEXT),
    part(
        "change_client_secret",
        Need::With("change_client_id"),
        SECRET,
    ),
    part(
        "prepare_client_id",
        Need::With("prepare_client_secret"),
        TEXT,
    ),
    part(
        "prepare_client_secret",
        Need::With("prepare_client_id"),
        SECRET,
    ),
    part(
        "mandate_client_id",
        Need::With("mandate_client_secret"),
        TEXT,
    ),
    part(
        "mandate_client_secret",
        Need::With("mandate_client_id"),
        SECRET,
    ),
    part(
        "machine_client_id",
        Need::With("machine_client_secret"),
        TEXT,
    ),
    part(
        "machine_client_secret",
        Need::With("machine_client_id"),
        SECRET,
    ),
    part("groups_claim", Need::Never, TEXT),
    part("scopes", Need::Never, TEXTS),
    part("acting", Need::Never, ACTING),
];

pub(super) const MODEL: &[Part] = &[
    part("name", Need::Always, TEXT),
    part("address", Need::Always, ADDRESS),
    part("format", Need::Always, FORMAT),
    part("key", Need::Never, SECRET),
    part("outside", Need::Always, TRUTH),
    part(
        "price",
        Need::Never,
        admitted("inside.prices", Admits::Table(PRICES)),
    ),
];

const PRICES: &[Part] = &[
    part("currency", Need::Always, CURRENCY),
    part("input_per_million", Need::Always, PRICE),
    part("output_per_million", Need::Always, PRICE),
];

pub(super) const MONEY: &[Part] = &[
    part("currency", Need::Always, CURRENCY),
    part("amount", Need::Always, AMOUNT),
];
