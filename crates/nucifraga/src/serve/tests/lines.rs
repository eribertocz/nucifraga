//! The form of the lines (OPS-2.3).

use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_ports::{StoreFailure, StoredPath};
use tracing::Instrument;

use super::heard::Heard;
use crate::answer::{Fault, Faults};
use crate::broken::Broken;
use crate::serve::voice::{Voice, tell_broken};
use crate::texts::{Language, Value};

/// The end of every line of these tests.
const END: &str = "\"replica\":\"r1\",\"timestamp\":\"2026-12-23T10:00:00.000Z\"}\n";

fn voice() -> Voice {
    Voice::of(Language::English).unwrap()
}

#[test]
fn ops_2_3_a_line_is_an_object_with_its_fields() {
    let heard = Heard::begin();
    voice().note("serve.stopped", &[]);
    voice().ready("https://a.b");
    voice().not_renewed("server.tls_key");
    assert_eq!(
        heard.lines(),
        [
            format!("{{\"level\":\"info\",\"message\":\"Nucifraga stopped in order.\",{END}"),
            format!(
                "{{\"level\":\"info\",\"message\":\"Nucifraga 0.1.0 is ready at https://a.b.\",{END}"
            ),
            format!(
                "{{\"level\":\"error\",\"message\":\"server.tls_key could not be read again. The earlier one stays in use.\",{END}"
            ),
        ]
    );
}

#[tokio::test]
async fn ops_2_3_what_is_said_in_a_request_has_its_number_and_its_trace() {
    let heard = Heard::begin();
    let say = async || voice().note("probe.ok", &[]);
    let trace: Option<&str> = Some("t");
    let request = tracing::info_span!("request", request_id = "a", trace_id = trace);
    say().instrument(request).await;
    let without = tracing::info_span!("request", request_id = "b", trace_id = None::<&str>);
    say().instrument(without).await;
    say().await;
    let begins = "{\"level\":\"info\",\"message\":\"It answers.\",\"replica\":\"r1\",";
    let ends = "\"timestamp\":\"2026-12-23T10:00:00.000Z\"";
    assert_eq!(
        heard.lines(),
        [
            format!("{begins}\"request_id\":\"a\",{ends},\"trace_id\":\"t\"}}\n"),
            format!("{begins}\"request_id\":\"b\",{ends}}}\n"),
            format!("{begins}{ends}}}\n"),
        ]
    );
}

/// What a library says may hold anything, and so may a field that is not of the rule.
#[test]
fn ops_2_3_only_what_is_ours_and_of_the_rule_is_written() {
    let heard = Heard::begin();
    tracing::error!(target: "hyper", message = "of a library");
    let person = tracing::info_span!("request", person = "somebody");
    let _inside = person.enter();
    tracing::warn!(message = "a", person = "somebody", count = 1, debug = ?"somebody");
    let expected = format!("{{\"level\":\"warn\",\"message\":\"a\",{END}");
    assert_eq!(heard.lines(), [expected]);
}

#[test]
fn ops_2_3_whatever_a_text_holds_it_is_one_line() {
    let heard = Heard::begin();
    tracing::info!(message = "a\nb\"c\u{1b}\u{2028}");
    let lines = heard.lines();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].matches('\n').count(), 1);
    assert!(lines[0].contains("a\\nb\\\"c\\u001b"));
}

#[test]
fn ops_1_3_each_error_goes_in_its_line_with_its_code() {
    let heard = Heard::begin();
    let mut faults = Faults::default();
    (0..1_002).for_each(|_| {
        faults.push(Fault::new(Code::StoLocked, "", "storage.path", Vec::new()));
    });
    voice().faults(&faults);
    let lines = heard.lines();
    assert_eq!(lines.len(), 1_001);
    assert_eq!(
        lines[0],
        format!(
            "{{\"code\":\"NUC_STO_LOCKED\",\"level\":\"error\",\"message\":\"Another Nucifraga is using the same data. Nothing was touched. Wait until it ends, or stop it, and try again.\",{END}"
        )
    );
    assert!(lines[1_000].contains("There are 2 more like these."));
    voice().faults(&Faults::default());
    assert_eq!(heard.lines(), [""; 0]);
}

#[test]
fn sto_4_13_what_stays_closed_is_told_by_its_path_inside_the_storage() {
    let heard = Heard::begin();
    let path = |text: &str| StoredPath::ours(text).unwrap();
    let closed = [
        StoreFailure::Damaged(path("streams/audit/a")),
        StoreFailure::Refused(path("keys/b")),
        StoreFailure::Unavailable,
    ];
    voice().closed(&closed, Path::new("/data"));
    let lines = heard.lines();
    for (line, code, about) in [
        (
            &lines[0],
            "NUC_STO_DAMAGED",
            "This is damaged or missing: streams/audit/a.",
        ),
        (
            &lines[1],
            "NUC_STO_UNAVAILABLE",
            "The folder keys/b cannot be read or written.",
        ),
        (
            &lines[2],
            "NUC_STO_UNAVAILABLE",
            "The folder /data cannot be read or written.",
        ),
    ] {
        assert!(line.contains(code) && line.contains(about), "{line}");
    }
}

#[test]
fn eng_1_4_a_mistake_of_the_program_is_told_too() {
    let heard = Heard::begin();
    voice().note("no.such.text", &[]);
    voice().note("serve.ready", &[("version", Value::Whole(String::new()))]);
    let nothing = Fault::new(Code::StoLocked, "no-such-case", "", Vec::new());
    voice().faults(&nothing.into());
    tell_broken(&Broken::System);
    let lines = heard.lines();
    assert_eq!(lines.len(), 4);
    for (line, reason) in lines
        .iter()
        .zip(["no.such.text", "{address}", "no-such-case", "system"])
    {
        assert!(
            line.contains("\"NUC_API_INTERNAL\"") && line.contains(reason),
            "{line}"
        );
    }
}
