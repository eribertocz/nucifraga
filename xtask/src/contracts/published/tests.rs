use super::check;
use crate::finding::Finding;
use crate::tests::invented::{Invented, assert_one, this_repository};

const PATH: &str = "contracts/schemas/a-1.schema.json";
const SCHEMA: &str = r#"{"additionalProperties": false, "properties": {"one": {"enum": ["a", "b"]}, "two": {}}, "$defs": {"three": {}}}"#;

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
        check(&invented.repository).unwrap()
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
        &check(&invented.repository).unwrap(),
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
    assert!(check(&invented.repository).unwrap().is_empty());
}

#[test]
fn eng_3_1_without_a_release_there_is_nothing_to_compare() {
    let invented = released("trial");
    invented.write(&[(PATH, "{}")]);
    assert!(check(&invented.repository).unwrap().is_empty());
}

/// A tag of a branch that never came into this one is no release of it: what is compared is what the main branch
/// published.
#[test]
fn eng_3_1_a_tag_of_another_branch_is_not_a_release_of_this_one() {
    let invented = released("v0.1.0");
    invented.git(&["checkout", "--quiet", "-b", "other"]);
    invented.write(&[(PATH, "{}")]);
    invented.commit("feat: other");
    invented.git(&["tag", "v0.2.0"]);
    invented.git(&["checkout", "--quiet", "main"]);
    assert!(check(&invented.repository).unwrap().is_empty());
    invented.write(&[(PATH, "{}")]);
    let told = crate::tests::invented::told(&check(&invented.repository).unwrap());
    assert!(!told.is_empty() && told.iter().all(|one| one.contains("v0.1.0")));
}

/// A schema with this property `one`, released, and then with another one.
fn changed(before: &str, after: &str) -> Vec<Finding> {
    let schema =
        |one: &str| format!("{{\"properties\": {{\"one\": {one}}}, \"required\": [\"one\"]}}");
    let invented = Invented::new(&[(PATH, &schema(before))]);
    invented.git(&["tag", "v0.1.0"]);
    invented.write(&[(PATH, &schema(after))]);
    check(&invented.repository).unwrap()
}

#[test]
fn con_1_4_what_admits_less_needs_a_major_version() {
    for (before, after, place) in [
        (r#"{"type": "string"}"#, r#"{"type": "integer"}"#, "/type"),
        (
            r#"{"type": ["string", "null"]}"#,
            r#"{"type": "string"}"#,
            "/type",
        ),
        ("{}", r#"{"type": "string"}"#, "/type"),
        ("{}", r#"{"required": ["two"]}"#, "/required"),
        (
            r#"{"required": []}"#,
            r#"{"required": ["two"]}"#,
            "/required",
        ),
        (
            r#"{"required": ["two"]}"#,
            r#"{"required": []}"#,
            "/required",
        ),
        (r#"{"const": "1"}"#, r#"{"const": "2"}"#, "/const"),
        ("{}", r#"{"const": "2"}"#, "/const"),
        ("{}", r#"{"enum": ["a"]}"#, "/enum"),
        (r#"{"maxLength": 9}"#, r#"{"maxLength": 8}"#, "/maxLength"),
        ("{}", r#"{"maxItems": 8}"#, "/maxItems"),
        (r#"{"maximum": 9}"#, r#"{"maximum": 8}"#, "/maximum"),
        (r#"{"minimum": 1}"#, r#"{"minimum": 2}"#, "/minimum"),
        ("{}", r#"{"minLength": 1}"#, "/minLength"),
        (r#"{"minItems": 1}"#, r#"{"minItems": 2}"#, "/minItems"),
        (r#"{"pattern": "a"}"#, r#"{"pattern": "b"}"#, "/pattern"),
        ("{}", r#"{"uniqueItems": true}"#, "/uniqueItems"),
        (
            "{}",
            r#"{"additionalProperties": false}"#,
            "/additionalProperties",
        ),
        (
            "{}",
            r#"{"dependentRequired": {"a": ["b"]}}"#,
            "/dependentRequired",
        ),
        (
            r#"{"not": {"maximum": 1}}"#,
            r#"{"not": {"maximum": 2}}"#,
            "/not",
        ),
        (
            r#"{"items": {"maxLength": 9}}"#,
            r#"{"items": {"maxLength": 8}}"#,
            "/items/maxLength",
        ),
        (
            r#"{"oneOf": [{"maximum": 9}]}"#,
            r#"{"oneOf": [{"maximum": 8}]}"#,
            "/oneOf/0",
        ),
        (
            r#"{"oneOf": [{}, {"type": "null"}]}"#,
            r#"{"oneOf": [{}]}"#,
            "/oneOf",
        ),
        ("{}", "false", ""),
        (
            "{}",
            r#"{"properties": {"two": {"type": "string"}}}"#,
            "/properties/two",
        ),
        (
            r#"{"type": "object", "not": {"required": ["a", "b"]}}"#,
            r#"{"type": "object", "not": {"required": ["a", "b"]}, "properties": {"n": {"type": "integer"}}}"#,
            "/properties/n",
        ),
        (
            r#"{"oneOf": [{"maxLength": 5}, {"minLength": 6}]}"#,
            r#"{"oneOf": [{"maxLength": 50}, {"minLength": 6}]}"#,
            "/oneOf/0",
        ),
        (
            r#"{"oneOf": [{"items": {"enum": ["a"]}}, {}]}"#,
            r#"{"oneOf": [{"items": {"enum": ["a", "b"]}}, {}]}"#,
            "/oneOf/0",
        ),
        (r#"{"$schema": "a"}"#, r#"{"$schema": "b"}"#, "/$schema"),
    ] {
        let place = format!("`/properties/one{place}`");
        assert_one(
            &changed(before, after),
            &["CON-1.4", PATH, "v0.1.0", &place],
        );
    }
}

#[test]
fn con_1_4_what_only_adds_does_not() {
    for (before, after) in [
        (r#"{"title": "a"}"#, r#"{"description": "b"}"#),
        (r#"{"enum": ["a"]}"#, r#"{"enum": ["b", "a"]}"#),
        (r#"{"maxLength": 9}"#, r#"{"maxLength": 10}"#),
        (r#"{"minimum": 2}"#, r#"{"minimum": 1}"#),
        (
            r#"{"additionalProperties": false}"#,
            r#"{"additionalProperties": false, "properties": {"two": {"type": "string"}}}"#,
        ),
        ("{}", r#"{"$defs": {"two": {"type": "string"}}}"#),
        (
            r#"{"oneOf": [{"type": "null"}, {"type": "integer", "maximum": 1}]}"#,
            r#"{"oneOf": [{"type": "null"}, {"type": "integer", "maximum": 2}]}"#,
        ),
        (
            r#"{"oneOf": [{"title": "a"}, {"maximum": 1}]}"#,
            r#"{"oneOf": [{"title": "b"}, {"maximum": 1}]}"#,
        ),
        (
            r#"{"items": {"maxItems": 1}}"#,
            r#"{"items": {"maxItems": 2}}"#,
        ),
    ] {
        assert_eq!(changed(before, after), [], "{before}");
    }
}

/// Another major version is another file, beside the one before.
#[test]
fn con_1_4_a_major_version_lives_beside_the_one_before() {
    let invented = released("v0.1.0");
    let second = PATH.replace("-1.", "-2.");
    invented.write(&[(&second, "{\"const\": 2}")]);
    assert!(check(&invented.repository).unwrap().is_empty());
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

/// The place of what a schema no longer admits is told, with the schema.
#[test]
fn del_6_4_what_admits_more_passes_and_its_contrary_does_not() {
    let closed = |properties: &str, required: &str| {
        format!(
            "{{\"additionalProperties\": false, \"properties\": {{{properties}}}, \"required\": [{required}]}}"
        )
    };
    let (two, both) = (
        r#""two": {"const": 2}"#,
        r#""two": {"const": 2}, "new": {"const": 3}"#,
    );
    for (less, more, place) in [
        (
            r#"{"const": "a"}"#.to_owned(),
            r#"{"enum": ["a", "b"]}"#.to_owned(),
            "/enum/\"b\"",
        ),
        (
            r#"{"enum": ["a"]}"#.to_owned(),
            r#"{"enum": ["b", "a"]}"#.to_owned(),
            "/enum/\"b\"",
        ),
        (
            r#"{"maximum": 8}"#.to_owned(),
            r#"{"maximum": 9}"#.to_owned(),
            "/maximum",
        ),
        (closed(two, ""), closed(both, ""), "/properties/new"),
    ] {
        assert_eq!(changed(&less, &more), [], "{less}");
        let place = format!("`/properties/one{place}`");
        assert_one(&changed(&more, &less), &[PATH, "v0.1.0", &place]);
    }
    // A field that begins to be required, and a new one that is.
    for (before, after) in [
        (closed(both, "\"two\""), closed(both, "\"two\", \"new\"")),
        (closed(two, "\"two\""), closed(both, "\"two\", \"new\"")),
    ] {
        assert_one(
            &changed(&before, &after),
            &[PATH, "v0.1.0", "`/properties/one/required`"],
        );
    }
}

/// One value and a list of one are the same, and a value that is not in the list was taken away.
#[test]
fn del_6_4_a_constant_is_a_list_of_one_value() {
    for (before, after) in [
        (r#"{"const": "a"}"#, r#"{"enum": ["a"]}"#),
        (r#"{"enum": ["a"]}"#, r#"{"const": "a"}"#),
    ] {
        assert_eq!(changed(before, after), [], "{before}");
    }
    for (before, after, place) in [
        (r#"{"const": "a"}"#, r#"{"enum": ["b", "c"]}"#, "/const"),
        (r#"{"const": "a"}"#, r#"{"enum": []}"#, "/const"),
        (r#"{"const": 1}"#, r#"{"enum": ["1"]}"#, "/const"),
        (
            r#"{"enum": ["a", "b"]}"#,
            r#"{"const": "a"}"#,
            "/enum/\"b\"",
        ),
        (
            r#"{"not": {"const": "a"}}"#,
            r#"{"not": {"enum": ["a", "b"]}}"#,
            "/not",
        ),
        (
            r#"{"oneOf": [{"const": "a"}, {"const": "b"}]}"#,
            r#"{"oneOf": [{"enum": ["a", "b"]}, {"const": "b"}]}"#,
            "/oneOf/0",
        ),
    ] {
        let place = format!("`/properties/one{place}`");
        assert_one(&changed(before, after), &[PATH, "v0.1.0", &place]);
    }
}

/// What `nucifraga.backup` changes in 0.2.
#[test]
fn del_6_4_a_backup_may_have_another_layout() {
    let layout = |words: &str| {
        format!(
            "{{\"additionalProperties\": false, \"properties\": {{\"layout\": {{{words}}}}}, \"required\": [\"layout\"]}}"
        )
    };
    let before = layout(r#""const": "nucifraga 1""#);
    let after = layout(r#""description": "One.", "enum": ["nucifraga 1", "nucifraga 2"]"#);
    assert_eq!(changed(&before, &after), []);
    assert_one(
        &changed(&after, &before),
        &[
            "ENG-3.1",
            PATH,
            "`/properties/one/properties/layout/enum/\"nucifraga 2\"`",
        ],
    );
}
