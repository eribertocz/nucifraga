//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, Json, Refusal, Shape, Text, Whole, Word, fields::Fields, fields::Members, form,
};

/// A record. AUD-1.5. When it was, and in which replica, is said by the event that holds it (FMT-3.3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditRecord {
    /// What it was about. Which ones each act has is said by AUD-1.5.
    pub about: AuditRecordAbout,
    /// `act`.
    pub act: AuditRecordAct,
    /// With which authority: what the administrator wrote, or whoever may run a command in the computer.
    pub authority: AuditRecordAuthority,
    /// Who.
    pub by: AuditRecordBy,
    /// Which one, by the table of AUD-1.5. Otherwise, null.
    pub code: Option<Text<form::ErrorCode, 0, 64>>,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `result`.
    pub result: AuditRecordResult,
}

impl Shape for AuditRecord {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let about = fields.required("about")?;
        let act = fields.required("act")?;
        let authority = fields.required("authority")?;
        let by = fields.required("by")?;
        let code = fields.required("code")?;
        fields.constant("contract", "nucifraga.audit_record")?;
        let contract_version = fields.required("contract_version")?;
        let result = fields.required("result")?;
        fields.end()?;
        Ok(Self {
            about,
            act,
            authority,
            by,
            code,
            contract_version,
            result,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("about", Some(&self.about));
        members.add("act", Some(&self.act));
        members.add("authority", Some(&self.authority));
        members.add("by", Some(&self.by));
        members.add("code", Some(&self.code));
        members.constant("contract", "nucifraga.audit_record");
        members.add("contract_version", Some(&self.contract_version));
        members.add("result", Some(&self.result));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditRecordAbout {
    /// What `backup.sha256` of the backup says.
    pub backup: Option<Text<form::Digest, 0, 200>>,
    /// `backup_at`.
    pub backup_at: Option<Text<form::Moment, 0, 200>>,
    /// The SHA-256 of the bytes of the file of configuration.
    pub configuration: Option<Text<form::Digest, 0, 200>>,
    /// `hash`.
    pub hash: Option<Text<form::Digest, 0, 200>>,
    /// The `kid` of a key that signs.
    pub key: Option<Text<form::Bytes<32>, 0, 43>>,
    /// `key_before`.
    pub key_before: Option<Text<form::Bytes<32>, 0, 43>>,
    /// That of an event or of a seal.
    pub number: Option<Whole<1, 9007199254740991>>,
    /// What was asked of `restore`.
    pub order: Option<AuditRecordAboutOrder>,
    /// Inside the storage.
    pub path: Option<Text<form::StoragePath, 0, 300>>,
    /// `since`.
    pub since: Option<Text<form::Moment, 0, 200>>,
    /// The version of Nucifraga that did it.
    pub version: Option<Text<form::Version, 0, 40>>,
}

impl Shape for AuditRecordAbout {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let backup = fields.optional("backup")?;
        let backup_at = fields.optional("backup_at")?;
        let configuration = fields.optional("configuration")?;
        let hash = fields.optional("hash")?;
        let key = fields.optional("key")?;
        let key_before = fields.optional("key_before")?;
        let number = fields.optional("number")?;
        let order = fields.optional("order")?;
        let path = fields.optional("path")?;
        let since = fields.optional("since")?;
        let version = fields.optional("version")?;
        fields.end()?;
        Ok(Self {
            backup,
            backup_at,
            configuration,
            hash,
            key,
            key_before,
            number,
            order,
            path,
            since,
            version,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("backup", self.backup.as_ref());
        members.add("backup_at", self.backup_at.as_ref());
        members.add("configuration", self.configuration.as_ref());
        members.add("hash", self.hash.as_ref());
        members.add("key", self.key.as_ref());
        members.add("key_before", self.key_before.as_ref());
        members.add("number", self.number.as_ref());
        members.add("order", self.order.as_ref());
        members.add("path", self.path.as_ref());
        members.add("since", self.since.as_ref());
        members.add("version", self.version.as_ref());
        members.json()
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AuditRecordAboutOrder {
    /// `first`.
    First,
    /// `again`.
    Again,
    /// `undo`.
    Undo,
    /// `apart`.
    Apart,
}

impl Word for AuditRecordAboutOrder {
    const ALL: &'static [Self] = &[Self::First, Self::Again, Self::Undo, Self::Apart];

    fn word(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Again => "again",
            Self::Undo => "undo",
            Self::Apart => "apart",
        }
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AuditRecordAct {
    /// `service.started`.
    ServiceStarted,
    /// `service.refused`.
    ServiceRefused,
    /// `service.stopped`.
    ServiceStopped,
    /// `key.begun`.
    KeyBegun,
    /// `storage_key.changed`.
    StorageKeyChanged,
    /// `restore.done`.
    RestoreDone,
    /// `restore.undone`.
    RestoreUndone,
    /// `restore.kept`.
    RestoreKept,
    /// `stream.expired`.
    StreamExpired,
    /// `damage.found`.
    DamageFound,
    /// `damage.ended`.
    DamageEnded,
    /// `clock.doubted`.
    ClockDoubted,
    /// `clock.agreed`.
    ClockAgreed,
    /// `copy.late`.
    CopyLate,
    /// `copy.back`.
    CopyBack,
}

impl Word for AuditRecordAct {
    const ALL: &'static [Self] = &[
        Self::ServiceStarted,
        Self::ServiceRefused,
        Self::ServiceStopped,
        Self::KeyBegun,
        Self::StorageKeyChanged,
        Self::RestoreDone,
        Self::RestoreUndone,
        Self::RestoreKept,
        Self::StreamExpired,
        Self::DamageFound,
        Self::DamageEnded,
        Self::ClockDoubted,
        Self::ClockAgreed,
        Self::CopyLate,
        Self::CopyBack,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::ServiceStarted => "service.started",
            Self::ServiceRefused => "service.refused",
            Self::ServiceStopped => "service.stopped",
            Self::KeyBegun => "key.begun",
            Self::StorageKeyChanged => "storage_key.changed",
            Self::RestoreDone => "restore.done",
            Self::RestoreUndone => "restore.undone",
            Self::RestoreKept => "restore.kept",
            Self::StreamExpired => "stream.expired",
            Self::DamageFound => "damage.found",
            Self::DamageEnded => "damage.ended",
            Self::ClockDoubted => "clock.doubted",
            Self::ClockAgreed => "clock.agreed",
            Self::CopyLate => "copy.late",
            Self::CopyBack => "copy.back",
        }
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AuditRecordAuthority {
    /// `configuration`.
    Configuration,
    /// `operator`.
    Operator,
}

impl Word for AuditRecordAuthority {
    const ALL: &'static [Self] = &[Self::Configuration, Self::Operator];

    fn word(self) -> &'static str {
        match self {
            Self::Configuration => "configuration",
            Self::Operator => "operator",
        }
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AuditRecordBy {
    /// `service`.
    Service,
    /// `command`.
    Command,
}

impl Word for AuditRecordBy {
    const ALL: &'static [Self] = &[Self::Service, Self::Command];

    fn word(self) -> &'static str {
        match self {
            Self::Service => "service",
            Self::Command => "command",
        }
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AuditRecordResult {
    /// `begun`.
    Begun,
    /// `done`.
    Done,
    /// `refused`.
    Refused,
    /// `failed`.
    Failed,
}

impl Word for AuditRecordResult {
    const ALL: &'static [Self] = &[Self::Begun, Self::Done, Self::Refused, Self::Failed];

    fn word(self) -> &'static str {
        match self {
            Self::Begun => "begun",
            Self::Done => "done",
            Self::Refused => "refused",
            Self::Failed => "failed",
        }
    }
}

impl Contract for AuditRecord {
    const NAME: &'static str = "nucifraga.audit_record";
    const MAJOR: u64 = 1;
}
