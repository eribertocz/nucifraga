//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{Contract, Json, Refusal, Shape, Text, Word, fields::Fields, fields::Members, form};

/// An error. ERR-1.9. The texts come in the language of the person.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Error {
    /// `class`.
    pub class: crate::types::shared::Class,
    /// `code`.
    pub code: Text<form::ErrorCode, 0, 64>,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `did_not_happen`.
    pub did_not_happen: Text<form::Free, 1, 500>,
    /// `message`.
    pub message: Text<form::Free, 1, 500>,
    /// `module`, with what is there only if it is.
    pub module: Option<ErrorModule>,
    /// `request_id`.
    pub request_id: Text<form::Identifier, 0, 200>,
    /// no; yes; or after: when the header Retry-After, a new reading or a sign-in allows it.
    pub retry: ErrorRetry,
    /// `what_to_do`.
    pub what_to_do: Text<form::Free, 1, 500>,
}

impl Shape for Error {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let class = fields.required("class")?;
        let code = fields.required("code")?;
        fields.constant("contract", "nucifraga.error")?;
        let contract_version = fields.required("contract_version")?;
        let did_not_happen = fields.required("did_not_happen")?;
        let message = fields.required("message")?;
        let module = fields.optional("module")?;
        let module_code = fields.optional("module_code")?;
        if module.is_none() && module_code.is_some() {
            return Err(Refusal::here("dependentRequired"));
        }
        let request_id = fields.required("request_id")?;
        let retry = fields.required("retry")?;
        let what_to_do = fields.required("what_to_do")?;
        fields.end()?;
        Ok(Self {
            class,
            code,
            contract_version,
            did_not_happen,
            message,
            module: module.map(|module| ErrorModule {
                module,
                module_code,
            }),
            request_id,
            retry,
            what_to_do,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("class", Some(&self.class));
        members.add("code", Some(&self.code));
        members.constant("contract", "nucifraga.error");
        members.add("contract_version", Some(&self.contract_version));
        members.add("did_not_happen", Some(&self.did_not_happen));
        members.add("message", Some(&self.message));
        members.add("module", self.module.as_ref().map(|group| &group.module));
        members.add(
            "module_code",
            self.module
                .as_ref()
                .and_then(|group| group.module_code.as_ref()),
        );
        members.add("request_id", Some(&self.request_id));
        members.add("retry", Some(&self.retry));
        members.add("what_to_do", Some(&self.what_to_do));
        members.json()
    }
}

/// `module`, with what is there only if it is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ErrorModule {
    /// `module`.
    pub module: Text<form::ModuleName, 0, 200>,
    /// `module_code`.
    pub module_code: Option<Text<form::Free, 1, 100>>,
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ErrorRetry {
    /// `no`.
    No,
    /// `yes`.
    Yes,
    /// `after`.
    After,
}

impl Word for ErrorRetry {
    const ALL: &'static [Self] = &[Self::No, Self::Yes, Self::After];

    fn word(self) -> &'static str {
        match self {
            Self::No => "no",
            Self::Yes => "yes",
            Self::After => "after",
        }
    }
}

impl Contract for Error {
    const NAME: &'static str = "nucifraga.error";
    const MAJOR: u64 = 1;
}
