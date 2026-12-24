//! What a table of TOML holds under a name with points.

use toml::{Table, Value};

/// The value of `server.address`, for example.
pub(crate) fn find<'a>(table: &'a Table, name: &str) -> Option<&'a Value> {
    let (above, last) = name.rsplit_once('.').unwrap_or(("", name));
    match above {
        "" => table.get(last),
        above => find(table, above)?.get(last),
    }
}
