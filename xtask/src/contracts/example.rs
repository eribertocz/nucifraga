//! The examples of a schema: `contracts/examples/<contract>-<major>/<kind>/<name>.json`.

use super::Schema;

const ENDING: &str = ".json";
const ENDING_OF_EXPECTED: &str = ".expected.json";

pub(super) struct Example {
    pub(super) path: String,
    pub(super) name: String,
}

impl Example {
    /// The file that says which word of the schema refuses it, if it is invalid.
    pub(super) fn expected(&self) -> String {
        let without = self.path.trim_end_matches(ENDING);
        format!("{without}{ENDING_OF_EXPECTED}")
    }
}

/// Those of a kind, `valid` or `invalid`, in the order of the files.
pub(super) fn examples(schema: &Schema, kind: &str, files: &[String]) -> Vec<Example> {
    let folder = format!("contracts/examples/{}/{kind}/", schema.name());
    let inside = files.iter().filter_map(|path| {
        let name = path.strip_prefix(&folder)?.strip_suffix(ENDING)?;
        (!path.ends_with(ENDING_OF_EXPECTED)).then(|| Example {
            path: path.clone(),
            name: name.to_owned(),
        })
    });
    inside.collect()
}
