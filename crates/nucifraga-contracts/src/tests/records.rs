//! A record of `audit` says all that it has to, and nothing that it must not (AUD-1).

use serde_json::{Value, json};

use crate::form::{Digest, Form};
use crate::types::audit_record_1::{AuditRecord, AuditRecordAct};
use crate::types::audit_start_1::AuditStart;
use crate::{Refusal, Shape, Word, hash};

fn record() -> Value {
    json!({
        "contract": "nucifraga.audit_record",
        "contract_version": "1.0.0",
        "act": "service.started",
        "by": "service",
        "authority": "configuration",
        "result": "done",
        "code": null,
        "about": {"version": "0.2.0", "configuration": "ab".repeat(32)},
    })
}

fn read(record: &Value) -> Result<AuditRecord, Refusal> {
    AuditRecord::read(&serde_json::to_vec(record).unwrap())
}

fn refused(at: &str, keyword: &'static str) -> Option<Refusal> {
    let at = at.to_owned();
    Some(Refusal::OutOfSchema { at, keyword })
}

/// Without one of its fields it is refused, and with all of them it is not.
fn is_refused_without(field: &str) {
    let mut record = record();
    assert!(read(&record).is_ok());
    record.as_object_mut().unwrap().remove(field).unwrap();
    assert_eq!(read(&record).err(), refused("", "required"), "{field}");
}

#[test]
fn aud_1_2_a_record_without_its_act_is_refused() {
    is_refused_without("act");
}

#[test]
fn aud_1_2_a_record_without_who_is_refused() {
    is_refused_without("by");
}

#[test]
fn aud_1_2_a_record_without_its_authority_is_refused() {
    is_refused_without("authority");
}

#[test]
fn aud_1_2_a_record_without_its_result_is_refused() {
    is_refused_without("result");
}

/// That there was no code is said with `null`.
#[test]
fn aud_1_2_a_record_without_its_code_is_refused() {
    is_refused_without("code");
}

#[test]
fn aud_1_2_a_record_without_what_it_was_about_is_refused() {
    is_refused_without("about");
}

#[test]
fn aud_1_2_a_record_without_its_contract_is_refused() {
    is_refused_without("contract");
    is_refused_without("contract_version");
}

/// A figure, a text of a person, a token and a secret of the installation, where the hash of each one goes.
#[test]
fn aud_1_3_a_record_with_something_else_where_a_hash_goes_is_refused() {
    let secret = "0123456789abcdef".repeat(4).to_uppercase();
    for strange in [
        "1532.50",
        "How much did we sell in May?",
        "eyJhbGciOiJFZERTQSJ9.e30.c2lnbmF0dXJl",
        "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY",
        &secret,
    ] {
        assert!(!Digest::admits(strange));
        for field in ["configuration", "backup", "hash"] {
            let mut record = record();
            record["about"][field] = json!(strange);
            let at = format!("/about/{field}");
            assert_eq!(read(&record).err(), refused(&at, "pattern"), "{strange}");
        }
    }
    let mut record = record();
    record["about"]["hash"] = json!(1532);
    assert_eq!(read(&record).err(), refused("/about/hash", "type"));
}

/// None of its members is a free text: each one is refused with a question in it.
#[test]
fn aud_1_3_no_member_of_a_record_admits_a_text() {
    const MEMBERS: [&str; 11] = [
        "version",
        "configuration",
        "key",
        "key_before",
        "backup",
        "backup_at",
        "path",
        "number",
        "hash",
        "since",
        "order",
    ];
    for member in MEMBERS {
        let mut altered = record();
        altered["about"][member] = json!("How much?");
        assert!(read(&altered).is_err(), "{member}");
    }
    let mut altered = record();
    altered["about"]["question"] = json!("How much?");
    let unknown = refused("/about", "additionalProperties");
    assert_eq!(read(&altered).err(), unknown);
    // They are all: what an act carries is one of these.
    for act in AuditRecordAct::ALL {
        let carried = act.carries();
        let mut names = carried.always.iter().copied().chain(carried.sometimes);
        assert!(names.all(|name| MEMBERS.contains(&name)), "{act:?}");
    }
}

/// Calculated apart, by `H` of `models/record.py`, with the installation and the replica of the example.
#[test]
fn fmt_4_1_the_start_of_a_chain_has_the_hash_of_the_example() {
    for (seal, expected) in [
        (
            json!(null),
            "40603a9ec2910870011a32297976ab9aeb64b63757cde4d2e54ffdb21df63af8",
        ),
        (
            json!("ab".repeat(32)),
            "98bcaae9f4efc3b73a37cbb4802c260eaf0e565fbbdc0e3779720cbe03029f2a",
        ),
    ] {
        let start = json!({
            "contract": "nucifraga.audit_start",
            "contract_version": "1.0.0",
            "installation": "3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d",
            "replica": "r1",
            "seal": seal,
        });
        let start = AuditStart::read(&serde_json::to_vec(&start).unwrap()).unwrap();
        assert_eq!(hash(&start).as_str(), expected);
    }
}
