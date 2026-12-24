use super::{compare_types, write_types};
use crate::checks::Place;
use crate::checks::tests::context;
use crate::command;
use crate::finding::Difference;
use crate::tests::invented::{Invented, assert_one};
use crate::tests::whole::whole;

const TYPES: &str = "crates/nucifraga-contracts/src/types.rs";
const ONE: &str = "crates/nucifraga-contracts/src/types/one_1.rs";
const SOURCES: &str = "crates/nucifraga-contracts/src/tests/contracts.json";

/// A closed object with these properties, all required, and these words besides.
fn object(properties: &str, words: &str) -> String {
    let content: serde_json::Value = serde_json::from_str(properties).unwrap();
    let required: Vec<&String> = content.as_object().unwrap().keys().collect();
    let required = serde_json::to_string(&required).unwrap();
    let words = if words.is_empty() {
        format!("\"required\": {required}")
    } else {
        words.to_owned()
    };
    format!(
        "{{\"title\": \"One\", \"type\": \"object\", \"additionalProperties\": false, \"properties\": {properties}, {words}}}"
    )
}

fn repository(schema: &str) -> Invented {
    Invented::new(&[
        ("crates/nucifraga-contracts/Cargo.toml", ""),
        ("contracts/schemas/invented.one-1.schema.json", schema),
        ("contracts/examples/invented.one-1/valid/a.json", "{}"),
        (
            "contracts/examples/invented.one-1/invalid/b.json",
            "{\"a\": 1}",
        ),
        (
            "contracts/examples/invented.one-1/invalid/b.expected.json",
            "{\"at\": \"\"}",
        ),
    ])
}

fn compared(invented: &Invented) -> Vec<Difference> {
    compare_types(&invented.repository, &[]).unwrap()
}

/// The types of a contract with this schema.
fn generated(schema: &str) -> String {
    let invented = repository(schema);
    write_types(&invented.repository).unwrap();
    invented.repository.read(ONE).unwrap()
}

const NUMBER: &str = r#"{"a": {"type": "integer", "minimum": 1, "maximum": 6}}"#;

#[test]
fn con_1_3_generating_again_leaves_the_repository_without_changes() {
    let invented = repository(&object(NUMBER, ""));
    write_types(&invented.repository).unwrap();
    assert!(compared(&invented).is_empty());
    invented.commit("feat: types");
    write_types(&invented.repository).unwrap();
    assert_eq!(invented.git(&["status", "--porcelain"]), "");
    let sources = invented.repository.read(SOURCES).unwrap();
    let sources: serde_json::Value = serde_json::from_str(&sources).unwrap();
    assert_eq!(
        sources["invented.one-1"]["invalid"]["b"]["document"]["a"],
        1
    );
}

#[test]
fn con_1_3_types_that_are_not_those_of_the_schemas_are_told() {
    let invented = repository(&object(NUMBER, ""));
    write_types(&invented.repository).unwrap();
    let findings = || -> Vec<_> {
        compared(&invented)
            .into_iter()
            .map(|one| one.finding)
            .collect()
    };
    let good = invented.repository.read(ONE).unwrap();
    invented.write(&[(ONE, &good.replace("1, 6", "1, 7"))]);
    assert_one(&findings(), &["CON-1.3", ONE, "cargo xtask types"]);
    invented.write(&[(ONE, &good)]);
    let forgotten = ONE.replace("one", "two");
    invented.write(&[(&forgotten, "")]);
    assert_one(&findings(), &["CON-1.3", &forgotten]);
    write_types(&invented.repository).unwrap();
    assert!(findings().is_empty() && !invented.repository.exists(&forgotten));
    std::fs::remove_file(invented.repository.root().join(TYPES)).unwrap();
    assert_one(&findings(), &["CON-1.3", TYPES]);
}

/// The schema changes first and alone, so what it changes stops only who touches the types (FLU-1.2).
#[test]
fn con_1_3_a_schema_changes_before_its_types() {
    let invented = repository(&object(NUMBER, ""));
    write_types(&invented.repository).unwrap();
    for schema in [object("{}", ""), object(r#"{"a": {"type": "number"}}"#, "")] {
        invented.write(&[("contracts/schemas/invented.one-1.schema.json", &schema)]);
        for (file, touched) in [
            ("contracts/schemas/invented.one-1.schema.json", false),
            ("crates/nucifraga/src/main.rs", false),
            (ONE, true),
            ("xtask/src/contracts/types.rs", true),
        ] {
            let differences = compare_types(&invented.repository, &[file.to_owned()]).unwrap();
            assert!(!differences.is_empty(), "{file}");
            assert!(
                differences.iter().all(|one| one.touched == touched),
                "{file}"
            );
        }
    }
}

#[test]
fn con_1_3_each_word_of_a_schema_is_in_the_type() {
    for (property, of) in [
        (
            r#"{"type": "integer", "minimum": -1, "maximum": 6}"#,
            "pub a: Whole<-1, 6>,",
        ),
        (
            r#"{"type": "string", "minLength": 1, "maxLength": 9}"#,
            "pub a: Text<form::Free, 1, 9>,",
        ),
        (
            r#"{"type": "string", "pattern": "^[0-9a-f]{64}$", "maxLength": 200}"#,
            "pub a: Text<form::Digest, 0, 200>,",
        ),
        (
            r#"{"type": "array", "maxItems": 9, "items": {"type": "integer", "minimum": 0, "maximum": 1}}"#,
            "pub a: List<Whole<0, 1>, 0, 9>,",
        ),
        (
            r#"{"type": "array", "minItems": 2, "maxItems": 9, "uniqueItems": true, "items": {"type": "string", "maxLength": 1}}"#,
            "pub a: DistinctList<Text<form::Free, 0, 1>, 2, 9>,",
        ),
        (
            r#"{"oneOf": [{"type": "null"}, {"type": "integer", "minimum": 0, "maximum": 1}]}"#,
            "pub a: Option<Whole<0, 1>>,",
        ),
        (r#"{"enum": ["refused_by_model", "no"]}"#, "RefusedByModel"),
        (
            r#"{"const": "invented"}"#,
            "members.constant(\"a\", \"invented\");",
        ),
        (
            r#"{"type": "object", "not": {"required": ["b"]}}"#,
            "pub struct OneA(Object);",
        ),
        (
            r#"{"description": "What it is.", "enum": ["no"]}"#,
            "/// What it is.",
        ),
    ] {
        let code = generated(&object(&format!("{{\"a\": {property}}}"), ""));
        assert!(code.contains(of), "{property}\n{code}");
    }
    let optional = generated(&object(NUMBER, "\"description\": \"Two.\""));
    assert!(optional.contains("pub a: Option<Whole<1, 6>>,") && optional.contains("/// One. Two."));
}

/// Passed over, the type would admit what the schema refuses.
#[test]
fn con_1_3_what_a_type_cannot_say_is_never_passed_over() {
    for (property, reason) in [
        (
            r#"{"type": "integer", "minimum": 1, "maximum": 6, "multipleOf": 2}"#,
            "`multipleOf`",
        ),
        (r#"{"type": "integer", "minimum": 1}"#, "no `maximum`"),
        (r#"{"type": "string"}"#, "no `maxLength`"),
        (
            r#"{"type": "string", "maxLength": 1.5}"#,
            "not a whole number",
        ),
        (
            r#"{"type": "string", "maxLength": 9, "pattern": "^a$"}"#,
            "no form of the code has `^a$`",
        ),
        (r#"{"type": "number"}"#, "its `type`"),
        (r#"{"type": 1}"#, "`type` is not a text"),
        (r#"{"enum": [1]}"#, "not a list of texts"),
        (
            r#"{"type": "array", "maxItems": 1, "uniqueItems": false, "items": {"const": "a"}}"#,
            "`uniqueItems`",
        ),
        (
            r#"{"type": "array", "maxItems": 1, "items": {"const": "a"}}"#,
            "only a field is a constant",
        ),
        (
            r#"{"type": "array", "maxItems": 1, "items": true}"#,
            "it is not an object",
        ),
        (r#"{"type": "object", "properties": {}}"#, "CON-1.1"),
        (
            r#"{"type": "object", "not": {"maxProperties": 1}}"#,
            "only `required`",
        ),
        (r#"{"oneOf": [{"const": "a"}]}"#, "two sides"),
        (
            r#"{"oneOf": [{"type": "object", "not": {"required": ["b"]}}, {"type": "object", "not": {"required": ["c"]}}]}"#,
            "no name",
        ),
        (
            r#"{"type": "object", "additionalProperties": false, "properties": {}, "required": ["b"]}"#,
            "it requires `b`",
        ),
        (
            r#"{"type": "object", "additionalProperties": false, "properties": {"b": {"enum": ["c"]}}, "dependentRequired": {"b": ["c"]}}"#,
            "`dependentRequired`",
        ),
        (
            r#"{"type": "object", "additionalProperties": false, "properties": {"b": {"const": "c"}}}"#,
            "is optional",
        ),
    ] {
        let invented = repository(&object(&format!("{{\"a\": {property}}}"), ""));
        let problem = write_types(&invented.repository).unwrap_err().to_string();
        assert!(problem.contains(reason), "{property}: {problem}");
        assert!(!invented.repository.exists(TYPES));
    }
}

#[test]
fn con_1_3_a_contract_says_the_name_of_its_file() {
    let schema = |name: &str| object(&format!("{{\"contract\": {{\"const\": \"{name}\"}}}}"), "");
    let code = generated(&schema("invented.one"));
    assert!(
        code.contains("const NAME: &'static str = \"invented.one\";"),
        "{code}"
    );
    assert!(!generated(&object(NUMBER, "")).contains("NAME"));
    for bad in [
        schema("invented.two"),
        "{\"title\": \"a\", \"enum\": [\"b\"]}".to_owned(),
        "{}".to_owned(),
    ] {
        assert!(write_types(&repository(&bad).repository).is_err(), "{bad}");
    }
}

/// What two contracts say with the same words can be taken from one to the other.
#[test]
fn con_1_3_the_words_of_two_contracts_are_one_type() {
    let words = |field: &str| {
        object(
            &format!("{{\"{field}\": {{\"enum\": [\"a\", \"b\"]}}}}"),
            "",
        )
    };
    let invented = repository(&words("class"));
    let second = "contracts/schemas/invented.two-1.schema.json";
    invented.write(&[(second, &words("class"))]);
    write_types(&invented.repository).unwrap();
    let shared = invented
        .repository
        .read(&ONE.replace("one_1", "shared"))
        .unwrap();
    assert!(shared.contains("pub enum Class {"));
    for file in [ONE.to_owned(), ONE.replace("one", "two")] {
        let code = invented.repository.read(&file).unwrap();
        assert!(
            code.contains("pub class: crate::types::shared::Class,"),
            "{code}"
        );
    }
    let without_name = repository(&words("other"));
    without_name.write(&[(second, &words("other"))]);
    let problem = write_types(&without_name.repository)
        .unwrap_err()
        .to_string();
    assert!(problem.contains("they have no name"), "{problem}");
}

/// The command looks at them, and not only the tests.
#[test]
fn con_1_3_the_check_of_the_repository_compares_the_types() {
    let invented = Invented::new(&whole());
    invented.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    invented.git(&["checkout", "--quiet", "-b", "issue-3-a"]);
    invented.write(&[
        (
            "crates/nucifraga-contracts/Cargo.toml",
            "[package]\nname = \"nucifraga-contracts\"\n",
        ),
        ("crates/nucifraga-contracts/src/lib.rs", ""),
        (ONE, "// Written by hand.\n"),
    ]);
    let context = context(invented.repository.clone(), Place::Here);
    let mut screen = Vec::new();
    let arguments = ["check", "repository"].map(str::to_owned);
    command::run(&arguments, &context, &mut screen).unwrap();
    let screen = String::from_utf8(screen).unwrap();
    assert!(screen.contains("(CON-1.3)"), "{screen}");
}
