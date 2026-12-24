use super::check_contracts;
use crate::tests::invented::{Invented, assert_one, this_repository};

const PATH: &str = "contracts/schemas/a-1.schema.json";
const SCHEMA: &str =
    r#"{"properties": {"one": {"enum": ["a", "b"]}, "two": {}}, "$defs": {"three": {}}}"#;

fn released(tag: &str) -> Invented {
    let invented = Invented::new(&[(PATH, SCHEMA)]);
    invented.git(&["tag", tag]);
    invented
}

#[test]
fn eng_3_1_what_the_last_release_has_is_not_removed() {
    let invented = released("v0.1.0");
    let after = |schema: &str| {
        invented.write(&[(PATH, schema)]);
        check_contracts(&invented.repository).unwrap()
    };
    assert!(after(SCHEMA).is_empty());
    assert!(after(&SCHEMA.replace("\"two\"", "\"new\": {}, \"two\"")).is_empty());
    assert_one(
        &after(&SCHEMA.replace(", \"two\": {}", "")),
        &["ENG-3.1", PATH, "v0.1.0", "/properties/two"],
    );
    assert_one(
        &after(&SCHEMA.replace(", \"b\"", "")),
        &["ENG-3.1", "/properties/one/enum/\"b\""],
    );
    assert_one(
        &after(&SCHEMA.replace("\"three\": {}", "")),
        &["ENG-3.1", "/$defs/three"],
    );
    std::fs::remove_file(invented.repository.root().join(PATH)).unwrap();
    assert_one(
        &check_contracts(&invented.repository).unwrap(),
        &["ENG-3.1", PATH, "removes it"],
    );
}

#[test]
fn eng_3_1_it_is_compared_with_the_newest_release() {
    let invented = released("v0.9.0");
    invented.write(&[(PATH, "{\"properties\": {\"one\": {}}}")]);
    invented.commit("feat: less");
    for tag in ["v0.10.0", "other"] {
        invented.git(&["tag", tag]);
    }
    assert!(check_contracts(&invented.repository).unwrap().is_empty());
}

#[test]
fn eng_3_1_without_a_release_there_is_nothing_to_compare() {
    let invented = released("trial");
    invented.write(&[(PATH, "{}")]);
    assert!(check_contracts(&invented.repository).unwrap().is_empty());
}

/// Each kept example is read, and says which contract and what it expects by its place.
#[test]
fn eng_3_2_every_kept_example_is_read() {
    let repository = this_repository();
    let files = repository.files().unwrap();
    let examples: Vec<&String> = files
        .iter()
        .filter(|path| path.starts_with("contracts/examples/"))
        .collect();
    assert!(!examples.is_empty());
    for path in examples {
        let parts: Vec<&str> = path.split('/').collect();
        let [_, _, contract, kind, name] = parts[..] else {
            panic!("{path}")
        };
        serde_json::from_str::<serde_json::Value>(&repository.read(path).unwrap()).unwrap();
        assert!(
            repository.exists(&format!("contracts/schemas/{contract}.schema.json")),
            "{path}"
        );
        assert!(matches!(kind, "valid" | "invalid"), "{path}");
        if kind == "invalid" && !name.ends_with(".expected.json") {
            assert!(
                repository.exists(&path.replace(".json", ".expected.json")),
                "{path}"
            );
        }
    }
}
