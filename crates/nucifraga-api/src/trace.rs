//! The trace of a request, which may come from another program (API-1.8).

use axum::http::HeaderMap;

/// The identifier of the trace that a `traceparent` continues: `00-<32 digits>-<16 digits>-<2 digits>`. Nothing, if there is
/// none, there are several, or it does not have the form of the recommendation of W3C.
pub(crate) fn trace_of(heads: &HeaderMap) -> Option<&str> {
    let mut parents = heads.get_all("traceparent").iter();
    let (Some(parent), None) = (parents.next(), parents.next()) else {
        return None;
    };
    let parent = parent.to_str().ok()?;
    let mut parts = parent.split('-');
    let mut digits = |length: usize| {
        let part = parts.next()?;
        let is_digit = |one: u8| matches!(one, b'0'..=b'9' | b'a'..=b'f');
        (part.len() == length && part.bytes().all(is_digit)).then_some(part)
    };
    let version = digits(2)?;
    let [trace, caller] = [digits(32)?, digits(16)?];
    digits(2)?;
    let has_more = parts.next().is_some();
    let is_nothing = |part: &str| part.bytes().all(|one| one == b'0');
    // A later version may add something at its end, and `ff` is none.
    let has_form = version != "ff" && !(version == "00" && has_more);
    (has_form && !is_nothing(trace) && !is_nothing(caller)).then_some(trace)
}
