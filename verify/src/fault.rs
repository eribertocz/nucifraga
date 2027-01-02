//! What is found, and what is told although it is no fault (FMT-4.11).

/// A fault of the record. Each one is one `NUC_AUD_BROKEN`, with the path where it is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Fault {
    pub(crate) path: String,
    pub(crate) form: Form,
}

/// How a fault is said.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Form {
    Altered,
    /// What should be there is nowhere in its stream.
    Missing,
    /// The record goes back to the seal `number`, and outside there is up to `outside`.
    Cut {
        number: u64,
        outside: u64,
    },
    /// The seal `number` has a key that nobody accepted.
    Key {
        number: u64,
        kid: String,
    },
}

impl Fault {
    pub(crate) fn altered(path: impl Into<String>) -> Self {
        Self::new(path, Form::Altered)
    }

    pub(crate) fn missing(path: impl Into<String>) -> Self {
        Self::new(path, Form::Missing)
    }

    pub(crate) fn new(path: impl Into<String>, form: Form) -> Self {
        Self {
            path: path.into(),
            form,
        }
    }
}

/// What a program that verifies always says, in the order of TXT-3. The first ones are how it ended.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Said {
    Ok,
    Failed,
    None,
    StorageOnly,
    OutsideOnly,
    Unsealed,
    KeyChanged,
    KeyReplaced,
    KeyUnknown,
    Restored,
    RestoredUnknown,
    Joined,
    Expired,
    OutsideBegins,
    OutsideBehind,
    NotJoined,
    NoList,
}

impl Said {
    /// The key of its text.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Ok => "audit.ok",
            Self::Failed => "audit.failed",
            Self::None => "audit.none",
            Self::StorageOnly => "audit.storage-only",
            Self::OutsideOnly => "audit.outside-only",
            Self::Unsealed => "audit.unsealed",
            Self::KeyChanged => "audit.key-changed",
            Self::KeyReplaced => "audit.key-replaced",
            Self::KeyUnknown => "audit.key-unknown",
            Self::Restored => "audit.restored",
            Self::RestoredUnknown => "audit.restored-unknown",
            Self::Joined => "audit.joined",
            Self::Expired => "audit.expired",
            Self::OutsideBegins => "audit.outside-begins",
            Self::OutsideBehind => "audit.outside-behind",
            Self::NotJoined => "audit.not-joined",
            Self::NoList => "audit.no-list",
        }
    }
}

/// A sentence with what fills its braces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Note {
    pub(crate) said: Said,
    pub(crate) values: Vec<(&'static str, String)>,
}

impl Note {
    pub(crate) fn new(said: Said, values: &[(&'static str, String)]) -> Self {
        Self {
            said,
            values: values.to_vec(),
        }
    }
}

/// `2027-01-05 14:03 UTC`, from an instant as it is stored.
pub(crate) fn date(at: &str) -> String {
    let day = at.get(..10).unwrap_or_default();
    let hour = at.get(11..16).unwrap_or_default();
    format!("{day} {hour} UTC")
}
