use nucifraga_contracts::{Code, Word};

use super::specification::{page, quoted, repository, rows, section};
use crate::texts::{Catalog, Language};

const PARTS: [&str; 3] = ["happened", "not_done", "next"];

/// Every text of the catalog of the program, with its whole key.
pub(super) fn catalog(language: Language) -> Vec<(String, String)> {
    let path = format!("crates/nucifraga/src/texts/{}.toml", language.word());
    let table: toml::Table = page(&path).parse().unwrap();
    let mut texts = Vec::new();
    gather("", &table, &mut texts);
    texts.sort();
    texts
}

fn gather(above: &str, table: &toml::Table, texts: &mut Vec<(String, String)>) {
    for (name, value) in table {
        let key = format!("{above}{name}");
        match value {
            toml::Value::Table(inner) => gather(&format!("{key}."), inner, texts),
            text => texts.push((key, text.as_str().unwrap().to_owned())),
        }
    }
}

/// The errors of this version, by the key of their case.
pub(super) fn errors() -> Vec<(Code, String)> {
    let texts = catalog(Language::English).into_iter();
    let keys = texts.filter_map(|(key, _)| Some(key.strip_suffix(".happened")?.to_owned()));
    keys.map(|key| {
        let word = key.split('.').next().unwrap().to_uppercase();
        let code = Code::ALL.iter().find(|code| code.word() == word);
        (*code.unwrap_or_else(|| panic!("{word}")), key)
    })
    .collect()
}

#[test]
fn txt_1_4_every_text_of_the_catalogs_is_read_by_its_key() {
    for &language in Language::ALL {
        let read = Catalog::of(language).unwrap();
        for (key, text) in catalog(language) {
            assert_eq!(read.text(&key).unwrap(), text);
        }
        assert!(read.text("check").is_err() && read.text("check.other").is_err());
    }
}

/// The key of a case is what the specification calls it, without commas and with `-` in the place of each space.
#[test]
fn txt_1_4_the_texts_of_the_errors_are_those_of_the_specification() {
    let page = page("spec/reference/texts.md");
    let errors = section(&page, "several cases, the case.\n\n", "\n\n");
    let catalogs = [Language::English, Language::Spanish].map(|one| Catalog::of(one).unwrap());
    let mut key = String::new();
    let mut read = 0;
    for row in rows(errors) {
        let [name, part, texts @ ..] = row.as_slice() else {
            panic!("{row:?}")
        };
        if let Some(code) = quoted(name).first() {
            let case = name
                .rsplit_once("`, ")
                .map(|(_, case)| case.replace(',', "").replace(' ', "-"));
            key = code.to_lowercase() + &case.map(|case| format!(".{case}")).unwrap_or_default();
        }
        for (catalog, text) in catalogs.iter().zip(texts) {
            let written = catalog.text(&format!("{key}.{part}")).unwrap();
            assert_eq!(written, text.replace('`', ""), "{key}.{part}");
            read += 1;
        }
    }
    assert!(read > 100, "{read}");
}

#[test]
fn err_1_3_every_error_has_its_three_parts_in_both_languages() {
    for &language in Language::ALL {
        let read = Catalog::of(language).unwrap();
        for (_, error) in errors() {
            for part in PARTS {
                let text = read.text(&format!("{error}.{part}")).unwrap();
                assert!(!text.trim().is_empty(), "{error}.{part}");
            }
        }
    }
}

#[test]
fn err_1_7_every_code_has_its_cause_and_its_remedy() {
    let errors = errors();
    for code in Code::ALL {
        assert!(errors.iter().any(|(one, _)| one == code), "{code:?}");
    }
}

#[test]
fn err_1_2_every_code_has_the_class_of_the_list() {
    let page = page("spec/reference/codes.md");
    let listed = rows(&page);
    for code in Code::ALL {
        let row = listed.iter().find(|row| quoted(row[0]) == [code.word()]);
        assert_eq!(quoted(row.unwrap()[1]), [code.class().word()], "{code:?}");
    }
    let errors = self::page("spec/behavior/errors.md");
    let classes = section(&errors, "**ERR-1.2.** Classes: ", "\n");
    let words: Vec<&str> = nucifraga_contracts::types::shared::Class::ALL
        .iter()
        .map(|class| class.word())
        .collect();
    assert_eq!(quoted(classes), words);
}

/// The texts of the code that look like a sentence: three words, or two that begin with a capital letter or end with a
/// point, without what fills them. It does not see one word alone nor a text of several lines: that is for the review.
fn sentences(code: &str) -> Vec<&str> {
    let lines = code
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"));
    let texts = lines.flat_map(|line| line.split('"').skip(1).step_by(2));
    texts
        .filter(|text| {
            let fixed = without(&without(text, '{', '}'), '<', '>');
            let words = fixed.split_whitespace().filter(|word| {
                let word = word.trim_end_matches(['.', ',', ':', ';', '!', '?']);
                !word.is_empty() && word.chars().all(char::is_alphabetic)
            });
            let is_marked = fixed.starts_with(char::is_uppercase) || fixed.ends_with('.');
            words.count() >= if is_marked { 2 } else { 3 }
        })
        .collect()
}

/// A text without what goes between two signs.
fn without(text: &str, opens: char, closes: char) -> String {
    let mut parts = text.split(opens);
    let first = parts.next().unwrap_or_default().to_owned();
    let rest = parts.map(|part| part.split_once(closes).map_or(part, |(_, after)| after));
    first + &rest.collect::<String>()
}

#[test]
fn eng_1_10_no_text_for_persons_is_in_the_code() {
    assert_eq!(
        sentences("say(\"It was not done.\");\n// \"one two three\""),
        ["It was not done."]
    );
    for text in [
        "Not found.",
        "The {file} is damaged, sorry: {why} failed",
        "it is not there",
    ] {
        assert_eq!(sentences(&format!("say(\"{text}\");")), [text]);
    }
    for form in [
        "keys change <new key file> [--with-damage]",
        "audit verify",
        "{day} {minutes} UTC",
    ] {
        assert_eq!(sentences(&format!("say(\"{form}\");")), [""; 0]);
    }
    let mut folders = vec![repository().join("crates/nucifraga/src")];
    let mut read = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() && path.file_name().unwrap() != "tests" {
                folders.push(path);
            } else if path.extension().is_some_and(|form| form == "rs") {
                let code = std::fs::read_to_string(&path).unwrap();
                assert_eq!(sentences(&code), [""; 0], "{}", path.display());
                read += 1;
            }
        }
    }
    assert!(read > 5);
}
