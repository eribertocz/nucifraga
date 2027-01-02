//! Every history and every attack of `models/record.py`.

use super::shared::{Cases, Report};

#[test]
fn fmt_4_11_each_case_of_the_model_has_the_same_faults_in_the_same_order() {
    let cases = Cases::read().all();
    assert!(cases.len() >= 92);
    let mut wrong = Vec::new();
    for case in &cases {
        let wanted: Vec<(&str, String)> = case
            .found
            .as_array()
            .unwrap()
            .iter()
            .map(|fault| {
                let text = |name: &str| fault[name].as_str().unwrap();
                (text("form"), text("about").to_owned())
            })
            .collect();
        let report = case.report();
        let found = report.faults();
        if found != wanted || report.exit() != if wanted.is_empty() { 0 } else { 5 } {
            wrong.push(format!("{}: {found:?}, and not {wanted:?}", case.name));
        }
        if let Some(reason) = other_facts(&case.found, &report) {
            wrong.push(format!("{}: {reason}", case.name));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The seals and the key that each fault has to say.
fn other_facts(wanted: &serde_json::Value, report: &Report) -> Option<String> {
    let findings = report.findings();
    for (fault, (_, _, message)) in wanted.as_array().unwrap().iter().zip(findings) {
        let words = match (&fault["number"], &fault["outside"], &fault["kid"]) {
            (number, outside, _) if outside.is_u64() => {
                format!("seal {number}, and the outside copy has up to {outside}.")
            }
            (number, _, kid) if number.is_u64() => {
                let kid = kid.as_str().unwrap();
                format!("Seal {number} is signed with a key that you did not accept: {kid}.")
            }
            _ => continue,
        };
        if !message.contains(&words) {
            return Some(format!("{message:?} does not say {words:?}"));
        }
    }
    None
}
