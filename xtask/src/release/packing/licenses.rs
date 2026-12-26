//! `NOTICES` as it is delivered: the list of the repository and, after it, the text of each licence, which most of them
//! ask to go with every copy.

use std::collections::BTreeMap;

use crate::dependencies::Delivered;
use crate::problem::Problem;
use crate::release::files::{names, read};

/// How the files with a licence or a notice begin, in lower case.
const BEGINNINGS: [&str; 6] = [
    "copying",
    "copyright",
    "licence",
    "license",
    "notice",
    "unlicense",
];
const LINE: &str = "\n----------------------------------------------------------------------\n\n";

/// `list` is the file of the repository, and `others` the texts of what is no library of Cargo, each with its name.
/// It fails if a library has no file with its licence: somebody has to look for it.
pub(super) fn notices(
    list: &str,
    libraries: &[Delivered],
    others: &[(&str, String)],
) -> Result<String, Problem> {
    // The same text is written once, with everything that has it.
    let mut texts: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for library in libraries {
        let name = format!("{} {}", library.name, library.version);
        let of_library = texts_of(library)?;
        if of_library.is_empty() {
            return Err(Problem::new(name, "it has no file with its licence"));
        }
        for text in of_library {
            texts.entry(text).or_default().push(name.clone());
        }
    }
    for (name, text) in others {
        let text = text.trim_end().to_owned();
        texts.entry(text).or_default().push((*name).to_owned());
    }
    let mut parts: Vec<(Vec<String>, String)> = texts
        .into_iter()
        .map(|(text, mut of)| {
            of.dedup();
            (of, text)
        })
        .collect();
    parts.sort();
    let parts = parts.iter().map(|(of, text)| {
        let of = of.join(", ");
        format!("{LINE}{of}:\n\n{text}\n")
    });
    Ok(format!("{list}{}", parts.collect::<String>()))
}

fn texts_of(library: &Delivered) -> Result<Vec<String>, Problem> {
    let mut texts = Vec::new();
    for name in names(&library.folder)? {
        let path = library.folder.join(&name);
        let begins = |beginning: &&str| name.to_lowercase().starts_with(*beginning);
        if path.is_file() && BEGINNINGS.iter().any(begins) {
            let text = String::from_utf8_lossy(&read(&path)?).replace("\r\n", "\n");
            texts.push(text.trim_end().to_owned());
        }
    }
    Ok(texts)
}

/// The text of a page of HTML, without its marks nor its empty lines.
pub(super) fn without_marks(page: &str) -> String {
    let mut text = String::new();
    for part in page.split('<') {
        // Only what goes before the first mark has none.
        text.push_str(part.split_once('>').map_or(part, |(_, after)| after));
    }
    let signs = [
        ("&#34;", "\""),
        ("&#39;", "'"),
        ("&#60;", "<"),
        ("&#62;", ">"),
        ("&amp;", "&"),
    ];
    for (written, sign) in signs {
        text = text.replace(written, sign);
    }
    let lines = text.lines().map(str::trim_end);
    let lines = lines.filter(|line| !line.is_empty());
    lines.map(|line| format!("{line}\n")).collect()
}

#[cfg(test)]
mod tests;
