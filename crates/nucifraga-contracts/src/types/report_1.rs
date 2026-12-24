//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, Json, List, Refusal, Shape, Text, Whole, fields::Fields, fields::Members, form,
};

/// What a command answers. OPS-1.3.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Report {
    /// `command`.
    pub command: Text<form::Free, 1, 60>,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `exit_code`.
    pub exit_code: Whole<0, 6>,
    /// `findings`.
    pub findings: List<ReportFinding, 0, 1000>,
    /// What is no fault, such as a key without effect yet.
    pub notes: List<Text<form::Free, 1, 500>, 0, 1000>,
    /// `version`.
    pub version: Text<form::Version, 0, 40>,
}

impl Shape for Report {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let command = fields.required("command")?;
        fields.constant("contract", "nucifraga.report")?;
        let contract_version = fields.required("contract_version")?;
        let exit_code = fields.required("exit_code")?;
        let findings = fields.required("findings")?;
        let notes = fields.required("notes")?;
        let version = fields.required("version")?;
        fields.end()?;
        Ok(Self {
            command,
            contract_version,
            exit_code,
            findings,
            notes,
            version,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("command", Some(&self.command));
        members.constant("contract", "nucifraga.report");
        members.add("contract_version", Some(&self.contract_version));
        members.add("exit_code", Some(&self.exit_code));
        members.add("findings", Some(&self.findings));
        members.add("notes", Some(&self.notes));
        members.add("version", Some(&self.version));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportFinding {
    /// The key of the configuration, or the path inside the storage. Never a secret.
    pub about: Text<form::Free, 0, 300>,
    /// `class`.
    pub class: crate::types::shared::Class,
    /// `code`.
    pub code: Text<form::ErrorCode, 0, 64>,
    /// `message`.
    pub message: Text<form::Free, 1, 500>,
    /// `what_to_do`.
    pub what_to_do: Text<form::Free, 1, 500>,
}

impl Shape for ReportFinding {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let about = fields.required("about")?;
        let class = fields.required("class")?;
        let code = fields.required("code")?;
        let message = fields.required("message")?;
        let what_to_do = fields.required("what_to_do")?;
        fields.end()?;
        Ok(Self {
            about,
            class,
            code,
            message,
            what_to_do,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("about", Some(&self.about));
        members.add("class", Some(&self.class));
        members.add("code", Some(&self.code));
        members.add("message", Some(&self.message));
        members.add("what_to_do", Some(&self.what_to_do));
        members.json()
    }
}

impl Contract for Report {
    const NAME: &'static str = "nucifraga.report";
    const MAJOR: u64 = 1;
}
