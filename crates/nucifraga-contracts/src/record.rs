//! What each act of the record says that it was about (AUD-1.5). The schema only says what all of them may.

use crate::types::audit_record_1::AuditRecordAct as Act;

/// The members of `about` in the record of an act.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Carried {
    /// Those that are always there.
    pub always: &'static [&'static str],
    /// That which is there only if there is something to say in it.
    pub sometimes: Option<&'static str>,
}

impl Act {
    /// What the record of this act carries.
    pub fn carries(self) -> Carried {
        let always: &[&str] = match self {
            Self::ServiceStarted | Self::ServiceRefused => &["version", "configuration"],
            Self::ServiceStopped => &[],
            Self::KeyBegun => &["key"],
            Self::StorageKeyChanged | Self::RestoreKept => &["version"],
            Self::RestoreDone => &["version", "order", "backup", "backup_at"],
            Self::RestoreUndone => &["version", "order"],
            Self::StreamExpired => &["path", "number", "hash"],
            Self::DamageFound | Self::DamageEnded => &["path"],
            Self::ClockDoubted | Self::ClockAgreed => &["since"],
            Self::CopyLate | Self::CopyBack => &["number", "since"],
        };
        let sometimes = match self {
            // The key that signed before, if there was one.
            Self::KeyBegun => Some("key_before"),
            // That of the record, if it is one.
            Self::DamageFound => Some("number"),
            _ => None,
        };
        Carried { always, sometimes }
    }
}
