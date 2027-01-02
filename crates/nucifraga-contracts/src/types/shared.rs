//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::Word;

/// A list of words that several contracts have.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Class {
    /// `invalid`.
    Invalid,
    /// `not_signed_in`.
    NotSignedIn,
    /// `not_allowed`.
    NotAllowed,
    /// `not_found`.
    NotFound,
    /// `conflict`.
    Conflict,
    /// `limit`.
    Limit,
    /// `unavailable`.
    Unavailable,
    /// `refused_by_model`.
    RefusedByModel,
    /// `internal`.
    Internal,
}

impl Word for Class {
    const ALL: &'static [Self] = &[
        Self::Invalid,
        Self::NotSignedIn,
        Self::NotAllowed,
        Self::NotFound,
        Self::Conflict,
        Self::Limit,
        Self::Unavailable,
        Self::RefusedByModel,
        Self::Internal,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::NotSignedIn => "not_signed_in",
            Self::NotAllowed => "not_allowed",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::Limit => "limit",
            Self::Unavailable => "unavailable",
            Self::RefusedByModel => "refused_by_model",
            Self::Internal => "internal",
        }
    }
}

/// A list of words that several contracts have.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum HeadKind {
    /// `proposal`.
    Proposal,
    /// `mandate`.
    Mandate,
    /// `uses`.
    Uses,
    /// `audit`.
    Audit,
}

impl Word for HeadKind {
    const ALL: &'static [Self] = &[Self::Proposal, Self::Mandate, Self::Uses, Self::Audit];

    fn word(self) -> &'static str {
        match self {
            Self::Proposal => "proposal",
            Self::Mandate => "mandate",
            Self::Uses => "uses",
            Self::Audit => "audit",
        }
    }
}

/// A list of words that several contracts have.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RestoreOrder {
    /// `first`.
    First,
    /// `again`.
    Again,
    /// `undo`.
    Undo,
    /// `apart`.
    Apart,
    /// `joined`.
    Joined,
    /// `none`.
    None,
}

impl Word for RestoreOrder {
    const ALL: &'static [Self] = &[
        Self::First,
        Self::Again,
        Self::Undo,
        Self::Apart,
        Self::Joined,
        Self::None,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Again => "again",
            Self::Undo => "undo",
            Self::Apart => "apart",
            Self::Joined => "joined",
            Self::None => "none",
        }
    }
}

/// A list of words that several contracts have.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RestorePlace {
    /// `read`.
    Read,
    /// `some`.
    Some,
    /// `silent`.
    Silent,
    /// `none`.
    None,
}

impl Word for RestorePlace {
    const ALL: &'static [Self] = &[Self::Read, Self::Some, Self::Silent, Self::None];

    fn word(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Some => "some",
            Self::Silent => "silent",
            Self::None => "none",
        }
    }
}

/// A list of words that several contracts have.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum StreamKind {
    /// `person`.
    Person,
    /// `grant`.
    Grant,
    /// `catalog`.
    Catalog,
    /// `feed`.
    Feed,
    /// `work`.
    Work,
    /// `conversation`.
    Conversation,
    /// `incidents`.
    Incidents,
    /// `notices`.
    Notices,
    /// `mission`.
    Mission,
    /// `proposal`.
    Proposal,
    /// `mandate`.
    Mandate,
    /// `watch`.
    Watch,
    /// `decision`.
    Decision,
    /// `craft`.
    Craft,
    /// `vocabulary`.
    Vocabulary,
    /// `seals`.
    Seals,
    /// `audit`.
    Audit,
    /// `authority`.
    Authority,
    /// `removals`.
    Removals,
    /// `uses`.
    Uses,
    /// `sessions`.
    Sessions,
    /// `usage`.
    Usage,
    /// `allowance`.
    Allowance,
    /// `models`.
    Models,
    /// `egress`.
    Egress,
    /// `signals`.
    Signals,
    /// `quality`.
    Quality,
}

impl Word for StreamKind {
    const ALL: &'static [Self] = &[
        Self::Person,
        Self::Grant,
        Self::Catalog,
        Self::Feed,
        Self::Work,
        Self::Conversation,
        Self::Incidents,
        Self::Notices,
        Self::Mission,
        Self::Proposal,
        Self::Mandate,
        Self::Watch,
        Self::Decision,
        Self::Craft,
        Self::Vocabulary,
        Self::Seals,
        Self::Audit,
        Self::Authority,
        Self::Removals,
        Self::Uses,
        Self::Sessions,
        Self::Usage,
        Self::Allowance,
        Self::Models,
        Self::Egress,
        Self::Signals,
        Self::Quality,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Grant => "grant",
            Self::Catalog => "catalog",
            Self::Feed => "feed",
            Self::Work => "work",
            Self::Conversation => "conversation",
            Self::Incidents => "incidents",
            Self::Notices => "notices",
            Self::Mission => "mission",
            Self::Proposal => "proposal",
            Self::Mandate => "mandate",
            Self::Watch => "watch",
            Self::Decision => "decision",
            Self::Craft => "craft",
            Self::Vocabulary => "vocabulary",
            Self::Seals => "seals",
            Self::Audit => "audit",
            Self::Authority => "authority",
            Self::Removals => "removals",
            Self::Uses => "uses",
            Self::Sessions => "sessions",
            Self::Usage => "usage",
            Self::Allowance => "allowance",
            Self::Models => "models",
            Self::Egress => "egress",
            Self::Signals => "signals",
            Self::Quality => "quality",
        }
    }
}
