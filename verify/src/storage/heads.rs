//! The heads of the last seal: the index, each part, and that they give its hash (the third part of FMT-4.11).

use std::path::Path;

use serde_json::Value;

use super::blob;
use crate::canonical;
use crate::disk::{self, Found, Refused};
use crate::fault::Fault;
use crate::hash::Hash;
use crate::record::{Line, Seal, hash_in};
use crate::schema::{Schemas, admits};

/// The lines of every part that can be read, and the first thing broken.
pub(super) fn read(
    storage: &Path,
    seal: &Seal,
    schemas: &Schemas,
) -> Result<(Vec<Line>, Option<Fault>), Refused> {
    let index = match document(storage, seal.heads_blob, seal.heads, &schemas.heads_index)? {
        Ok(index) => index,
        Err(fault) => return Ok((Vec::new(), Some(fault))),
    };
    let mut lines = Vec::new();
    let mut first = None;
    let parts = index.get("parts").and_then(Value::as_array);
    for part in parts.into_iter().flatten() {
        let (Some(name), Some(hash)) = (hash_in(part, "blob"), hash_in(part, "hash")) else {
            continue;
        };
        match document(storage, name, hash, &schemas.heads)? {
            Ok(part) => {
                let listed = part.get("lines").and_then(Value::as_array);
                lines.extend(listed.into_iter().flatten().filter_map(Line::read));
            }
            Err(fault) => first = first.or(Some(fault)),
        }
    }
    Ok((lines, first))
}

/// What a blob in clear holds (FMT-5.3), if it is what its name, its schema and its hash say.
fn document(
    storage: &Path,
    name: Hash,
    hash: Hash,
    schema: &Value,
) -> Result<Result<Value, Fault>, Refused> {
    let path = blob(name);
    let found = disk::file(storage, Path::new(&path))?.and_then(|bytes| {
        let document = canonical::read(bytes.strip_prefix(b"\n")?)?;
        let right = Hash::of_bytes(&bytes) == name
            && admits(schema, &document)
            && Hash::of_document(&document) == Some(hash);
        right.then_some(document)
    });
    Ok(match found {
        Found::Whole(document) => Ok(document),
        Found::Nothing => Err(Fault::missing(path)),
        Found::Unreadable => Err(Fault::altered(path)),
    })
}
