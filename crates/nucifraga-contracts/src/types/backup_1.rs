//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, DistinctList, Json, List, Refusal, Shape, Text, Whole, Word, fields::Fields,
    fields::Members, form,
};

/// The index of a backup. STO-4.1. The file backup.json. `files` is in the order of the bytes of `path`, and has every file of the backup but this one and `backup.sha256`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Backup {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// What was already damaged, or not there, when the backup was made (STO-4.12). Empty without --with-damage, but for losses already accepted.
    pub damaged: DistinctList<Text<form::ObjectPath, 0, 300>, 0, 1000000>,
    /// `files`.
    pub files: List<BackupFile, 2, 100000000>,
    /// `installation`.
    pub installation: Text<form::Uuid, 0, 200>,
    /// nucifraga 1 is that of 0.1.
    pub layout: BackupLayout,
    /// Streams that expired or were deleted while it was being made (STO-4.1).
    pub left_out: DistinctList<Text<form::StreamPath, 0, 200>, 0, 1000000>,
    /// `made_by`.
    pub made_by: Text<form::Version, 0, 40>,
    /// The last seal it holds: its number, and its hash without its signatures (FMT-2.6). null: there was none yet.
    pub seal: Option<BackupSeal>,
}

impl Shape for Backup {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        fields.constant("contract", "nucifraga.backup")?;
        let contract_version = fields.required("contract_version")?;
        let damaged = fields.required("damaged")?;
        let files = fields.required("files")?;
        let installation = fields.required("installation")?;
        let layout = fields.required("layout")?;
        let left_out = fields.required("left_out")?;
        let made_by = fields.required("made_by")?;
        let seal = fields.required("seal")?;
        fields.end()?;
        Ok(Self {
            at,
            contract_version,
            damaged,
            files,
            installation,
            layout,
            left_out,
            made_by,
            seal,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("at", Some(&self.at));
        members.constant("contract", "nucifraga.backup");
        members.add("contract_version", Some(&self.contract_version));
        members.add("damaged", Some(&self.damaged));
        members.add("files", Some(&self.files));
        members.add("installation", Some(&self.installation));
        members.add("layout", Some(&self.layout));
        members.add("left_out", Some(&self.left_out));
        members.add("made_by", Some(&self.made_by));
        members.add("seal", Some(&self.seal));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackupFile {
    /// `path`.
    pub path: Text<form::BackupPath, 0, 300>,
    /// `sha256`.
    pub sha256: Text<form::Digest, 0, 200>,
    /// `size`.
    pub size: Whole<0, 9007199254740991>,
}

impl Shape for BackupFile {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let path = fields.required("path")?;
        let sha256 = fields.required("sha256")?;
        let size = fields.required("size")?;
        fields.end()?;
        Ok(Self { path, sha256, size })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("path", Some(&self.path));
        members.add("sha256", Some(&self.sha256));
        members.add("size", Some(&self.size));
        members.json()
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum BackupLayout {
    /// `nucifraga 1`.
    Nucifraga1,
    /// `nucifraga 2`.
    Nucifraga2,
}

impl Word for BackupLayout {
    const ALL: &'static [Self] = &[Self::Nucifraga1, Self::Nucifraga2];

    fn word(self) -> &'static str {
        match self {
            Self::Nucifraga1 => "nucifraga 1",
            Self::Nucifraga2 => "nucifraga 2",
        }
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BackupSeal {
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `number`.
    pub number: Whole<1, 9007199254740991>,
}

impl Shape for BackupSeal {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let hash = fields.required("hash")?;
        let number = fields.required("number")?;
        fields.end()?;
        Ok(Self { hash, number })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("hash", Some(&self.hash));
        members.add("number", Some(&self.number));
        members.json()
    }
}

impl Contract for Backup {
    const NAME: &'static str = "nucifraga.backup";
    const MAJOR: u64 = 1;
}
