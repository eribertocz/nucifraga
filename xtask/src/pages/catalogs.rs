//! A text for persons is in both catalogs (CIN-1.4). A catalog is a pair of files `en` and `es` in the same folder.

use std::collections::BTreeMap;

use crate::finding::Finding;
use crate::repository::Page;

const RULE: &str = "CIN-1.4";

pub(super) type Texts = BTreeMap<String, String>;

/// Where the programs that are delivered have theirs.
const PLACES: [&str; 2] = ["crates/", "verify/"];

pub(crate) fn check_catalogs(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let delivered = |page: &&Page| PLACES.iter().any(|place| page.path.starts_with(place));
    for page in pages.iter().filter(delivered) {
        let Some(other) = other_language(&page.path) else {
            continue;
        };
        let here = match read(page) {
            Ok(texts) => texts,
            Err(reason) => {
                findings.push(Finding::new(RULE, &page.path, reason));
                continue;
            }
        };
        let there = pages.iter().find(|one| one.path == other);
        let there = there.and_then(|page| read(page).ok()).unwrap_or_default();
        for (key, text) in here {
            if text.trim().is_empty() {
                findings.push(Finding::new(RULE, &page.path, format!("`{key}` is empty")));
            }
            if !there.contains_key(&key) {
                findings.push(Finding::new(
                    RULE,
                    &page.path,
                    format!("`{key}` is not in {other}"),
                ));
            }
        }
    }
    findings
}

/// The file with the same texts in the other language.
fn other_language(path: &str) -> Option<String> {
    let (folder, name) = path.rsplit_once('/')?;
    let (language, form) = name.split_once('.')?;
    let other = match (language, form) {
        ("en", "json" | "toml") => "es",
        ("es", "json" | "toml") => "en",
        _ => return None,
    };
    Some(format!("{folder}/{other}.{form}"))
}

/// Its texts by their whole key, `error.route.happened`.
pub(super) fn read(page: &Page) -> Result<Texts, String> {
    let value = if page.path.ends_with(".json") {
        serde_json::from_str(&page.content).map_err(|error| error.to_string())?
    } else {
        toml::from_str(&page.content).map_err(|error| error.to_string())?
    };
    let mut texts = Texts::new();
    gather(&value, "", &mut texts);
    Ok(texts)
}

fn gather(value: &serde_json::Value, key: &str, texts: &mut Texts) {
    if let serde_json::Value::Object(inner) = value {
        for (name, value) in inner {
            let key = if key.is_empty() {
                name.clone()
            } else {
                format!("{key}.{name}")
            };
            gather(value, &key, texts);
        }
    } else {
        let text = value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned);
        texts.insert(key.to_owned(), text);
    }
}
