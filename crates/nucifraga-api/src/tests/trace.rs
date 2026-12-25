use axum::http::{HeaderMap, HeaderValue};

use crate::trace::trace_of;

const TRACE: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

fn trace(parents: &[&str]) -> Option<String> {
    let mut heads = HeaderMap::new();
    for parent in parents {
        heads.append("traceparent", HeaderValue::from_str(parent).unwrap());
    }
    trace_of(&heads).map(str::to_owned)
}

#[test]
fn api_1_8_a_traceparent_that_arrives_continues() {
    for parent in [
        format!("00-{TRACE}-00f067aa0ba902b7-01"),
        format!("00-{TRACE}-00f067aa0ba902b7-00"),
        format!("cc-{TRACE}-00f067aa0ba902b7-01"),
        format!("cc-{TRACE}-00f067aa0ba902b7-01-of a later version"),
    ] {
        assert_eq!(trace(&[&parent]).as_deref(), Some(TRACE), "{parent}");
    }
}

#[test]
fn api_1_8_a_traceparent_without_its_form_is_as_none() {
    let good = format!("00-{TRACE}-00f067aa0ba902b7-01");
    for parent in [
        String::new(),
        "00".to_owned(),
        good.to_uppercase(),
        good.replace("00f0", "00g0"),
        good.replace("4bf9", "4bf"),
        good.replace(TRACE, &"0".repeat(32)),
        good.replace("00f067aa0ba902b7", &"0".repeat(16)),
        good.replacen("00", "ff", 1),
        format!("{good}-more"),
        format!("{good}0"),
        good.replacen("-01", "", 1),
    ] {
        assert_eq!(trace(&[&parent]), None, "{parent}");
    }
    assert_eq!(trace(&[]), None);
    assert_eq!(trace(&[&good, &good]), None);
}
