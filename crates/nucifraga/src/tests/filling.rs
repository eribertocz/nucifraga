use nucifraga_contracts::UtcInstant;

use crate::texts::{Catalog, Language, Value, shortened};

fn catalogs() -> [Catalog; 2] {
    [Language::English, Language::Spanish].map(|language| Catalog::of(language).unwrap())
}

#[test]
fn txt_1_5_a_long_value_keeps_its_beginning_and_its_end() {
    let hundred = "é".repeat(100);
    assert_eq!(shortened(&hundred), hundred);
    let long = format!("{}{}{}", "a".repeat(60), "b".repeat(9_900), "c".repeat(39));
    let short = format!("{}…{}", "a".repeat(60), "c".repeat(39));
    assert_eq!(shortened(&long), short);
    assert_eq!(shortened("a\u{1b}[2J\n\u{9b}"), "aU+001B[2JU+000AU+009B");
    assert_eq!(shortened(&"\0".repeat(10_000)).chars().count(), 100);
}

#[test]
fn txt_1_5_a_character_that_is_not_seen_is_written_as_its_number() {
    for (first, last) in [
        (0x00, 0x1f),
        (0x7f, 0xa0),
        (0xad, 0xad),
        (0x34f, 0x34f),
        (0x61c, 0x61c),
        (0x115f, 0x1160),
        (0x1680, 0x1680),
        (0x17b4, 0x17b5),
        (0x180b, 0x180f),
        (0x2000, 0x200f),
        (0x2028, 0x202f),
        (0x205f, 0x206f),
        (0x2800, 0x2800),
        (0x3000, 0x3000),
        (0x3164, 0x3164),
        (0xfe00, 0xfe0f),
        (0xfeff, 0xfeff),
        (0xffa0, 0xffa0),
        (0xfff0, 0xfffb),
        (0x13430, 0x1343f),
        (0x1bca0, 0x1bca3),
        (0x1d173, 0x1d17a),
        (0xe0000, 0xe0fff),
    ] {
        for number in first..=last {
            let one = char::from_u32(number).unwrap();
            assert_eq!(shortened(&format!("a{one}b")), format!("aU+{number:04X}b"));
        }
        for number in [first.checked_sub(1), Some(last + 1)].into_iter().flatten() {
            let one = char::from_u32(number).unwrap().to_string();
            assert_eq!(shortened(&one), one, "{number:x}");
        }
    }
    assert_eq!(shortened(" a b "), " a b ");
}

/// Of a path, also a space at the beginning or at the end of any of its parts.
#[test]
fn txt_1_5_a_space_at_an_end_of_a_part_of_a_path_is_seen() {
    use std::path::Path;

    use nucifraga_contracts::types::report_1::Report;
    use nucifraga_contracts::{Code, Shape};

    use crate::answer::{Answer, Faults};
    use crate::storage::of_argument;
    let [english, _] = catalogs();
    for (path, shown) in [
        (" ", "U+0020"),
        ("/a /b ", "/aU+0020/bU+0020"),
        ("keys/ y ", "keys/U+0020yU+0020"),
        (" d / e ", "U+0020dU+0020/U+0020eU+0020"),
        ("a/ /b", "a/U+0020/b"),
        ("a b/c d", "a b/c d"),
        (" a b", "U+0020a b"),
        ("a\u{202e}b", "aU+202Eb"),
    ] {
        let fault = of_argument(Code::StoNotEmpty, "folder", Path::new(path));
        let answer = Answer::new("backup", Faults::from(fault), Vec::new());
        let json = answer.json(&english).unwrap();
        let report = Report::read(json.as_bytes()).unwrap();
        let finding = &report.findings.items()[0];
        assert_eq!(finding.about.as_str(), shown);
        let start = format!("The folder {shown} is not empty.");
        assert!(finding.message.as_str().starts_with(&start), "{finding:?}");
    }
}

#[test]
fn txt_1_5_dates_and_sizes_are_written_in_each_language() {
    let instant = UtcInstant::ours("2026-12-23T10:00:59.999Z").unwrap();
    for catalog in catalogs() {
        let values = [("date", Value::Date(instant.clone()))];
        let said = catalog.fill("verify.ok", &values).unwrap();
        assert!(said.contains(" 2026-12-23 10:00 UTC "), "{said}");
    }
    let size = |bytes| {
        catalogs().map(|catalog| {
            let values = [("limit", Value::Size(bytes))];
            let said = catalog.fill("nuc_lim_too_large.happened", &values).unwrap();
            let (_, size) = said.trim_end_matches('.').split_once(": ").unwrap();
            size.to_owned()
        })
    };
    assert_eq!(size(1_610_612_736), ["1.5 GiB", "1,5 GiB"]);
    assert_eq!(size(1 << 20), ["1.0 MiB", "1,0 MiB"]);
    assert_eq!(size((1 << 20) - 1), ["1.0 MiB", "1,0 MiB"]);
    assert_eq!(size(1), ["0.0 KiB", "0,0 KiB"]);
    assert_eq!(size(512), ["0.5 KiB", "0,5 KiB"]);
    assert_eq!(size(u64::MAX), ["17179869184.0 GiB", "17179869184,0 GiB"]);
}

#[test]
fn txt_1_5_without_anything_alike_its_sentence_is_left_out() {
    let [english, spanish] = catalogs();
    let command = "nuc_del_command.unknown.next";
    let values = |near| {
        [
            ("near", near),
            ("commands", Value::Whole("check".to_owned())),
        ]
    };
    let near = Value::Whole("a.b".to_owned());
    assert_eq!(
        spanish.fill(command, &values(near)).unwrap(),
        "¿Quiso decir a.b? Estas son las órdenes: check."
    );
    assert_eq!(
        english.fill(command, &values(Value::Nothing)).unwrap(),
        "These are the commands: check."
    );
    let key = "nuc_del_configuration.unknown-key.next";
    assert_eq!(
        spanish.fill(key, &[("near", Value::Nothing)]).unwrap(),
        "Escriba ese nombre, o quite la línea."
    );
}

#[test]
fn txt_1_2_what_fills_the_braces_is_not_read_again() {
    let [english, spanish] = catalogs();
    let values = [("command", Value::Written("{near} {command}".to_owned()))];
    let said = english.fill("nuc_del_command.unknown.happened", &values);
    assert_eq!(
        said.unwrap(),
        "The command {near} {command} does not exist."
    );
    let admitted = [("admitted", Value::Text("admitted.storage.key".to_owned()))];
    assert_eq!(
        spanish
            .fill("nuc_del_configuration.value.next", &admitted)
            .unwrap(),
        "Admite esto: { file = \"ruta\" }, con un archivo creado por nucifraga keys new."
    );
    assert!(
        english
            .fill("nuc_del_configuration.value.next", &[])
            .is_err()
    );
}

#[test]
fn del_2_3_the_language_of_the_system_is_spanish_or_else_english() {
    let of = |variables: &[(&str, &str)]| {
        Language::of_system(|name| {
            let found = variables.iter().find(|(one, _)| *one == name);
            found.map(|(_, value)| (*value).to_owned())
        })
    };
    for spanish in ["es", "es_ES.UTF-8", "es-419", "ES@euro"] {
        assert_eq!(of(&[("LANG", spanish)]), Language::Spanish, "{spanish}");
    }
    for other in ["", "C", "fr_FR", "est", "en_US.UTF-8"] {
        assert_eq!(of(&[("LANG", other)]), Language::English, "{other}");
    }
    assert_eq!(of(&[]), Language::English);
    let first = [("LC_ALL", ""), ("LC_MESSAGES", "es"), ("LANG", "en")];
    assert_eq!(of(&first), Language::Spanish);
    assert_eq!(of(&[("LC_ALL", "en"), ("LANG", "es")]), Language::English);
}
