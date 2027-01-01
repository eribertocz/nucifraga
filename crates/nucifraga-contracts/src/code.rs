//! The codes of error that this version can give (ERR-1.1). Their texts are in the catalogs.

use crate::form::ErrorCode;
use crate::types::shared::Class;
use crate::{Text, Word};

/// A stable code. A version brings only those that it can give (ENG-1.8).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Code {
    /// `NUC_API_INTERNAL`.
    ApiInternal,
    /// `NUC_API_ROUTE`.
    ApiRoute,
    /// `NUC_AUD_BROKEN`.
    AudBroken,
    /// `NUC_AUD_CANNOT_RECORD`.
    AudCannotRecord,
    /// `NUC_AUD_NO_OUTSIDE_COPY`.
    AudNoOutsideCopy,
    /// `NUC_DEL_COMMAND`.
    DelCommand,
    /// `NUC_DEL_COMMAND_LATER`.
    DelCommandLater,
    /// `NUC_DEL_CONFIGURATION`.
    DelConfiguration,
    /// `NUC_DEL_LISTEN`.
    DelListen,
    /// `NUC_DEL_NOT_ANSWERING`.
    DelNotAnswering,
    /// `NUC_DEL_STATE_NEWER`.
    DelStateNewer,
    /// `NUC_LIM_TOO_LARGE`.
    LimTooLarge,
    /// `NUC_STO_DAMAGED`.
    StoDamaged,
    /// `NUC_STO_KEY`.
    StoKey,
    /// `NUC_STO_LOCKED`.
    StoLocked,
    /// `NUC_STO_NOTHING_KEPT`.
    StoNothingKept,
    /// `NUC_STO_NOT_CONDITIONAL`.
    StoNotConditional,
    /// `NUC_STO_NOT_EMPTY`.
    StoNotEmpty,
    /// `NUC_STO_UNAVAILABLE`.
    StoUnavailable,
}

impl Code {
    /// What kind of error it is (ERR-1.2).
    pub fn class(self) -> Class {
        match self {
            Self::ApiInternal | Self::AudBroken | Self::StoDamaged => Class::Internal,
            Self::ApiRoute => Class::NotFound,
            Self::DelCommand
            | Self::DelCommandLater
            | Self::DelConfiguration
            | Self::LimTooLarge
            | Self::StoKey
            | Self::StoNotConditional => Class::Invalid,
            Self::AudCannotRecord
            | Self::AudNoOutsideCopy
            | Self::DelListen
            | Self::DelNotAnswering
            | Self::StoUnavailable => Class::Unavailable,
            Self::DelStateNewer | Self::StoLocked | Self::StoNothingKept | Self::StoNotEmpty => {
                Class::Conflict
            }
        }
    }

    /// The code, as the documents write it.
    pub fn text(self) -> Text<ErrorCode, 0, 64> {
        Text::known(self.word().to_owned())
    }
}

impl Word for Code {
    const ALL: &'static [Self] = &[
        Self::ApiInternal,
        Self::ApiRoute,
        Self::AudBroken,
        Self::AudCannotRecord,
        Self::AudNoOutsideCopy,
        Self::DelCommand,
        Self::DelCommandLater,
        Self::DelConfiguration,
        Self::DelListen,
        Self::DelNotAnswering,
        Self::DelStateNewer,
        Self::LimTooLarge,
        Self::StoDamaged,
        Self::StoKey,
        Self::StoLocked,
        Self::StoNothingKept,
        Self::StoNotConditional,
        Self::StoNotEmpty,
        Self::StoUnavailable,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::ApiInternal => "NUC_API_INTERNAL",
            Self::ApiRoute => "NUC_API_ROUTE",
            Self::AudBroken => "NUC_AUD_BROKEN",
            Self::AudCannotRecord => "NUC_AUD_CANNOT_RECORD",
            Self::AudNoOutsideCopy => "NUC_AUD_NO_OUTSIDE_COPY",
            Self::DelCommand => "NUC_DEL_COMMAND",
            Self::DelCommandLater => "NUC_DEL_COMMAND_LATER",
            Self::DelConfiguration => "NUC_DEL_CONFIGURATION",
            Self::DelListen => "NUC_DEL_LISTEN",
            Self::DelNotAnswering => "NUC_DEL_NOT_ANSWERING",
            Self::DelStateNewer => "NUC_DEL_STATE_NEWER",
            Self::LimTooLarge => "NUC_LIM_TOO_LARGE",
            Self::StoDamaged => "NUC_STO_DAMAGED",
            Self::StoKey => "NUC_STO_KEY",
            Self::StoLocked => "NUC_STO_LOCKED",
            Self::StoNothingKept => "NUC_STO_NOTHING_KEPT",
            Self::StoNotConditional => "NUC_STO_NOT_CONDITIONAL",
            Self::StoNotEmpty => "NUC_STO_NOT_EMPTY",
            Self::StoUnavailable => "NUC_STO_UNAVAILABLE",
        }
    }
}
