//! What a person reads in an answer of the door (TXT-1.1, TXT-1.2).

use nucifraga_api::Texts;
use nucifraga_contracts::{Code, Identifier};

use crate::serve::wording::Wording;
use crate::texts::Language;

fn message(configured: Option<Language>, languages: Option<&str>) -> String {
    let wording = Wording::new(configured, Language::English).unwrap();
    let request = Identifier::ours("r7").unwrap();
    let told = wording.told(Code::ApiRoute, &request, languages);
    told.unwrap().message
}

const ENGLISH: &str = "That address does not exist.";
const SPANISH: &str = "Esa dirección no existe.";

#[test]
fn txt_1_1_the_language_is_that_of_the_browser_unless_the_configuration_says_one() {
    for (languages, expected) in [
        ("es", SPANISH),
        ("ES-mx", SPANISH),
        ("en-GB,es;q=0.9", ENGLISH),
        ("en;q=0.8, es;q=0.9", SPANISH),
        ("es;q=0.8, en;q=0.8", SPANISH),
        ("fr, de;q=0.9, es;q=0.1", SPANISH),
        ("es;q=0, en;q=0.001", ENGLISH),
        ("es;q=0", ENGLISH),
        ("es;q=2, en;q=0.1", ENGLISH),
        ("es;q=1.001, en;q=0.1", ENGLISH),
        ("es;q=0.9999, en;q=0.1", ENGLISH),
        ("es;q=0.+9, en;q=0.1", ENGLISH),
        ("es; q=1.000", SPANISH),
        ("es;level=1, en;q=0.1", ENGLISH),
        ("spanish", ENGLISH),
        ("*", ENGLISH),
        (",;,=;q=", ENGLISH),
        ("", ENGLISH),
    ] {
        assert_eq!(message(None, Some(languages)), expected, "{languages}");
        let spanish = message(Some(Language::Spanish), Some(languages));
        assert_eq!(spanish, SPANISH);
    }
    assert_eq!(message(None, None), ENGLISH);
}

#[test]
fn txt_1_1_each_error_of_the_door_has_its_three_parts() {
    let wording = Wording::new(None, Language::English).unwrap();
    let request = Identifier::ours("r7").unwrap();
    let told = |code| wording.told(code, &request, Some("es")).unwrap();
    let large = told(Code::LimTooLarge);
    assert!(large.message.ends_with(": 1,0 MiB."), "{}", large.message);
    assert_eq!(large.did_not_happen, "No se leyó y no se cambió nada.");
    assert_eq!(large.what_to_do, "Envíe menos, o envíelo por partes.");
    assert!(told(Code::ApiInternal).what_to_do.ends_with(": r7."));
    assert_eq!(told(Code::ApiRoute).what_to_do, "Revise la dirección.");
    // One that no route gives, because it needs what only a command knows.
    assert_eq!(wording.told(Code::DelListen, &request, None), None);
}
