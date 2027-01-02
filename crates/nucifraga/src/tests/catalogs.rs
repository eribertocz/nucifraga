use std::collections::{BTreeMap, BTreeSet};

use nucifraga_contracts::types::audit_record_1::AuditRecordAct;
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

/// The texts that the tables of errors of a page have for each key: that of the first version and those of later ones.
fn texts_of_errors(page: &str) -> BTreeMap<String, Vec<[&str; 2]>> {
    let mut texts: BTreeMap<String, Vec<[&str; 2]>> = BTreeMap::new();
    let title = |table: &str| {
        let cell = table.strip_prefix("| ")?.split(" |").next()?.to_owned();
        Some(match cell.strip_prefix("From ") {
            Some(later) => later.split_once(": ")?.1.to_owned(),
            None => cell,
        })
    };
    let is_of_errors =
        |table: &&str| title(table).is_some_and(|title| title.eq_ignore_ascii_case("code, case"));
    for table in page.split("\n\n").filter(is_of_errors) {
        let mut key = String::new();
        for row in rows(table) {
            let [name, part, english, spanish] = row[..] else {
                panic!("{row:?}")
            };
            if let Some(code) = quoted(name).first() {
                // The case, without commas and with `-` in the place of each space.
                let case = name
                    .rsplit_once("`, ")
                    .map(|(_, case)| format!(".{}", case.replace(',', "").replace(' ', "-")));
                key = code.to_lowercase() + &case.unwrap_or_default();
            }
            let of_key = texts.entry(format!("{key}.{part}")).or_default();
            of_key.push([english, spanish]);
        }
    }
    texts
}

/// The errors of a catalog that this page does not have, or has with other words in every version.
fn not_of_the_page(page: &str, language: Language, catalog: &[(String, String)]) -> Vec<String> {
    let said = texts_of_errors(page);
    let at = usize::from(language == Language::Spanish);
    let errors = catalog.iter().filter(|(key, _)| key.starts_with("nuc_"));
    let strange = errors.filter(|(key, text)| {
        let texts = said.get(key);
        !texts.is_some_and(|texts| texts.iter().any(|both| both[at] == text))
    });
    strange.map(|(key, _)| key.clone()).collect()
}

/// What the page has and the program does not yet is told by `cargo xtask check`, and refused in a release.
#[test]
fn txt_1_4_the_texts_of_the_errors_are_those_of_the_specification() {
    let page = page("spec/reference/texts.md");
    assert!(texts_of_errors(&page).len() > 100);
    for &language in Language::ALL {
        let catalog = catalog(language);
        assert_eq!(not_of_the_page(&page, language, &catalog), [""; 0]);
        let errors = catalog.iter().filter(|(key, _)| key.starts_with("nuc_"));
        assert!(errors.count() > 100);
    }
}

#[test]
fn txt_1_4_an_error_may_be_that_of_a_later_version() {
    const PAGE: &str = "| Code, case | Part | English | Spanish |
|---|---|---|---|
| `NUC_A`, one thing, new | happened | One. | Uno. |
| | next | Two. | Dos. |

**From 0.2,** these:

| From 0.2: code, case | Part | English | Spanish |
|---|---|---|---|
| `NUC_A`, one thing, new | happened | One, later. | Uno, luego. |
| `NUC_B` | happened | Three. | Tres. |

| From 0.2: key | English | Spanish |
|---|---|---|
| `nuc_c` | Four. | Cuatro. |
";
    let strange = |key: &str, text: &str, language| {
        let catalog = [(key.to_owned(), text.to_owned())];
        !not_of_the_page(PAGE, language, &catalog).is_empty()
    };
    let key = "nuc_a.one-thing-new.happened";
    for (key, english, spanish) in [
        (key, "One.", "Uno."),
        (key, "One, later.", "Uno, luego."),
        ("nuc_b.happened", "Three.", "Tres."),
        ("check.ok", "Of another test.", "De otra prueba."),
    ] {
        assert!(!strange(key, english, Language::English), "{english}");
        assert!(!strange(key, spanish, Language::Spanish), "{spanish}");
    }
    for (key, text) in [
        (key, "One, soon."),
        (key, "Uno."),
        ("nuc_a.happened", "One."),
        ("nuc_c", "Four."),
    ] {
        assert!(strange(key, text, Language::English), "{key}: {text}");
    }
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

/// What the rule says that the record of each act carries: its members, and those that are there only if something.
fn carried(row: &[&str], above: Option<&BTreeSet<String>>) -> BTreeSet<String> {
    const MEMBERS: [&str; 11] = [
        "version",
        "configuration",
        "key",
        "key_before",
        "backup",
        "backup_at",
        "path",
        "number",
        "hash",
        "since",
        "order",
    ];
    if row[3] == "The same" {
        return above.unwrap().clone();
    }
    let said = quoted(row[3]).into_iter();
    // The values of `order` go between the same signs.
    let members = said.filter(|name| MEMBERS.contains(name));
    members
        .map(|name| {
            let is_sometimes = row[3].contains(&format!("`{name}`, if "));
            format!("{name}{}", if is_sometimes { "?" } else { "" })
        })
        .collect()
}

#[test]
fn aud_1_5_the_acts_are_those_of_the_rule_and_of_the_schema_with_what_each_one_carries() {
    let audit = page("spec/behavior/audit.md");
    let table = section(&audit, "| Act | When | Result | `about` |", "\n\n");
    let table: String = table
        .lines()
        .map(|line| line.trim_start().to_owned() + "\n")
        .collect();
    let mut said: Vec<(&str, BTreeSet<String>)> = Vec::new();
    for row in rows(&table) {
        let of_row = carried(&row, said.last().map(|(_, above)| above));
        said.extend(quoted(row[0]).into_iter().map(|act| (act, of_row.clone())));
    }
    let of_code = AuditRecordAct::ALL.iter().map(|act| {
        let carries = act.carries();
        let always = carries.always.iter().map(|name| (*name).to_owned());
        let sometimes = carries.sometimes.map(|name| format!("{name}?"));
        (act.word(), always.chain(sometimes).collect())
    });
    let of_code: Vec<(&str, BTreeSet<String>)> = of_code.collect();
    assert_eq!(of_code, said);

    let schema = page("contracts/schemas/nucifraga.audit_record-1.schema.json");
    let acts = section(&schema, "\"act\": {", "]");
    let acts: Vec<&str> = acts.split('"').skip(3).step_by(2).collect();
    let of_code: Vec<&str> = AuditRecordAct::ALL.iter().map(|act| act.word()).collect();
    assert_eq!(acts, of_code);
    // Each member of `about` is of some act, and each act has only those.
    let about = section(&schema, "\"about\": {", "\u{0}");
    let about = about.lines().filter_map(|line| {
        let name = line.strip_prefix("        \"")?.strip_suffix("\": {")?;
        Some(name.to_owned())
    });
    let about: BTreeSet<String> = about.collect();
    let members = said.iter().flat_map(|(_, members)| members);
    let members = members.map(|name| name.trim_end_matches('?').to_owned());
    assert_eq!(about, members.collect());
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
