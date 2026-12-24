//! Events of earlier versions, which are never written again and are converted when they are read (STO-4.5).

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Refusal, Whole};

type SchemaVersion = Whole<1, 9_007_199_254_740_991>;

/// How the body of an event of one version is said in a later one.
pub struct Conversion {
    /// Of which streams.
    pub kind: StreamKind,
    /// The version that is converted.
    pub from: SchemaVersion,
    /// The later one.
    pub to: SchemaVersion,
    /// What it does. It refuses a body that is not of its version.
    pub convert: fn(StoredEventBodyClear) -> Result<StoredEventBodyClear, Refusal>,
}

/// The body of an event as the newest version says it, and which version that is. It goes from one to the next as far as
/// there are conversions.
///
/// # Errors
///
/// The body is not of the version that it says.
pub fn convert(
    conversions: &[Conversion],
    kind: StreamKind,
    mut version: SchemaVersion,
    mut body: StoredEventBodyClear,
) -> Result<(SchemaVersion, StoredEventBodyClear), Refusal> {
    let applies =
        |one: &&Conversion, version| one.kind == kind && one.from == version && one.to > version;
    while let Some(next) = conversions.iter().find(|one| applies(one, version)) {
        body = (next.convert)(body)?;
        version = next.to;
    }
    Ok((version, body))
}
