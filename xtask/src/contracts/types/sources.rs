//! The schemas and the examples from which the types were made, in one file for their tests.

use serde_json::{Map, Value, json};

use super::super::{Schema, examples, parse};
use crate::problem::Problem;
use crate::repository::Repository;

pub(super) fn write(repository: &Repository, schemas: &[Schema]) -> Result<String, Problem> {
    let files = repository.files()?;
    let read = |path: &str| parse(path, &repository.read(path)?);
    let mut sources = Map::new();
    for schema in schemas {
        let mut valid = Map::new();
        for example in examples(schema, "valid", &files) {
            valid.insert(example.name.clone(), read(&example.path)?);
        }
        let mut invalid = Map::new();
        for example in examples(schema, "invalid", &files) {
            let pair = json!({
                "document": read(&example.path)?,
                "expected": read(&example.expected())?,
            });
            invalid.insert(example.name.clone(), pair);
        }
        let source = json!({"schema": schema.content, "valid": valid, "invalid": invalid});
        sources.insert(schema.name(), source);
    }
    let mut text = serde_json::to_string_pretty(&Value::Object(sources))
        .map_err(|error| Problem::new("the schemas", error))?;
    text.push('\n');
    Ok(text)
}
