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
        "{{\"$schema\": \"https://json-schema.org/draft/2020-12/schema\", \"title\": \"One\", \"type\": \"object\", \"additionalProperties\": false, \"properties\": {properties}, {words}}}"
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
        (
            r#"{"type": "object", "additionalProperties": false, "properties": ["b"]}"#,
            "`properties` is not an object",
        ),
        (
            r#"{"type": "object", "additionalProperties": false, "properties": {}, "dependentRequired": ["b"]}"#,
            "`dependentRequired` is not an object",
        ),
        (
            r#"{"oneOf": [{"type": "null"}, {"oneOf": [{"type": "null"}, {"enum": ["b"]}]}]}"#,
            "`oneOf` inside `oneOf`",
        ),
        (
            r#"{"oneOf": [{"type": "null", "description": "b"}, {"enum": ["b"]}]}"#,
            "its `type`",
        ),
    ] {
        let invented = repository(&object(&format!("{{\"a\": {property}}}"), ""));
        let problem = write_types(&invented.repository).unwrap_err().to_string();
        assert!(problem.contains(reason), "{property}: {problem}");
        assert!(!invented.repository.exists(TYPES));
    }
}

/// What a field needs is another one that may not be there, and does not need a third.
#[test]
fn con_1_3_a_field_goes_only_with_one_that_is_optional() {
    let group = |needs: &str, required: &str| {
        let words = |name: &str| format!("\"{name}\": {{\"enum\": [\"{name}\"]}}");
        let properties = ["b", "c", "d"].map(words).join(", ");
        object(
            &format!("{{{properties}}}"),
            &format!("\"dependentRequired\": {needs}, \"required\": {required}"),
        )
    };
    let code = generated(&group(r#"{"c": ["b"]}"#, "[]"));
    assert!(
        code.contains("pub b: Option<OneB>,") && !code.contains("pub c: Option<OneC>,\n}\n\nimpl")
    );
    for (needs, required) in [
        (r#"{"c": ["b"]}"#, r#"["b"]"#),
        (r#"{"c": ["b"]}"#, r#"["c"]"#),
        (r#"{"c": ["b"], "d": ["c"]}"#, "[]"),
        (r#"{"b": ["c"], "c": ["d"]}"#, "[]"),
        (r#"{"c": ["b", "d"]}"#, "[]"),
    ] {
        let problem = write_types(&repository(&group(needs, required)).repository);
        let problem = problem.unwrap_err().to_string();
        assert!(problem.contains("`dependentRequired` joins"), "{problem}");
    }
}

#[test]
fn con_1_3_a_text_of_a_schema_is_the_same_in_the_code() {
    let code = generated(&object(r#"{"a": {"const": "x\\ny\"z"}}"#, ""));
    assert!(
        code.contains(r#"fields.constant("a", "x\\ny\"z")?;"#),
        "{code}"
    );
}

/// In another draft the same words say other things.
#[test]
fn con_1_1_a_schema_is_of_its_only_draft() {
    let good = object(NUMBER, "");
    for other in ["http://json-schema.org/draft-07/schema#", ""] {
        let bad = good.replace("https://json-schema.org/draft/2020-12/schema", other);
        let problem = write_types(&repository(&bad).repository).unwrap_err();
        assert!(problem.to_string().contains("2020-12"), "{problem}");
    }
}

/// `one_1` would be of whoever comes second.
#[test]
fn con_1_3_two_contracts_do_not_have_the_same_type() {
    let invented = repository(&object(NUMBER, ""));
    let other = "contracts/schemas/other.one-1.schema.json";
    invented.write(&[(other, &object(NUMBER, ""))]);
    let problem = write_types(&invented.repository).unwrap_err().to_string();
    assert!(
        problem.contains("other.one") && problem.contains("one_1"),
        "{problem}"
    );
}

const VERSION: &str =
    r#"{"type": "string", "maxLength": 40, "pattern": "^1\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$"}"#;

/// The major version enters in the hash, so the file and the documents say the same one.
#[test]
fn con_1_1_a_contract_says_the_version_of_its_file() {
    let name = r#""contract": {"const": "invented.one"}"#;
    let whole = object(&format!("{{{name}, \"contract_version\": {VERSION}}}"), "");
    assert!(generated(&whole).contains("Release<1>"));
    let second = whole.replace("^1", "^2");
    let (zeros, plus) = (whole.replace("^1", "^01"), whole.replace("^1", "^+1"));
    for bad in [
        &zeros,
        &plus,
        &second,
        &object(&format!("{{{name}}}"), ""),
        &object(&format!("{{\"contract_version\": {VERSION}}}"), ""),
    ] {
        let problem = write_types(&repository(bad).repository).unwrap_err();
        assert!(problem.to_string().contains("version 1"), "{problem}");
    }
    let invented = repository(&whole);
    invented.write(&[("contracts/schemas/invented.one-2.schema.json", &second)]);
    write_types(&invented.repository).unwrap();
    let code = invented
        .repository
        .read(&ONE.replace("one_1", "one_2"))
        .unwrap();
    assert!(
        code.contains("Release<2>") && code.contains("const MAJOR: u64 = 2;"),
        "{code}"
    );
}

#[test]
fn con_1_3_a_contract_says_the_name_of_its_file() {
    let schema = |name: &str| {
        object(
            &format!(
                "{{\"contract\": {{\"const\": \"{name}\"}}, \"contract_version\": {VERSION}}}"
            ),
            "",
        )
    };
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

#[test]
fn con_1_3_two_lists_of_words_do_not_have_the_same_name() {
    let schema = |words: &str| object(&format!("{{\"class\": {{\"enum\": [\"{words}\"]}}}}"), "");
    let invented = repository(&schema("a"));
    for (contract, words) in [("two", "a"), ("three", "b"), ("four", "b")] {
        let path = format!("contracts/schemas/invented.{contract}-1.schema.json");
        invented.write(&[(&path, &schema(words))]);
    }
    let problem = write_types(&invented.repository).unwrap_err().to_string();
    assert!(problem.contains("already that of others"), "{problem}");
}

/// Those that the contracts of 0.2 bring.
#[test]
fn con_1_3_each_pattern_of_the_record_has_its_form() {
    let inside = r"(format|installation|(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+)$";
    let path = format!("^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$)){inside}");
    for (pattern, most, form) in [
        ("^[A-Za-z0-9_-]{43}$", 43, "Bytes<32>"),
        ("^[A-Za-z0-9_-]{86}$", 86, "Bytes<64>"),
        ("^[0-9a-f]{2}$", 2, "TwoDigits"),
        ("^[0-9]{4}(0[1-9]|1[0-2])$", 6, "Month"),
        (&path, 300, "StoragePath"),
    ] {
        let property =
            format!("{{\"type\": \"string\", \"maxLength\": {most}, \"pattern\": \"{pattern}\"}}");
        let code = generated(&object(&format!("{{\"a\": {property}}}"), ""));
        let declared = format!("pub a: Text<form::{form}, 0, {most}>,");
        assert!(code.contains(&declared), "{pattern}\n{code}");
    }
}

#[test]
fn con_1_3_a_word_with_a_space_has_a_name() {
    let code = generated(&object(r#"{"a": {"enum": ["one 1", "one 2"]}}"#, ""));
    assert!(
        code.contains("Self::One1 => \"one 1\",") && code.contains("Self::One2 => \"one 2\","),
        "{code}"
    );
}

/// The same field has one list in some contracts and another one in others, and each list is one type.
#[test]
fn con_1_3_two_lists_of_a_field_have_two_names() {
    let schema =
        |field: &str, words: &str| object(&format!("{{\"{field}\": {{\"enum\": [{words}]}}}}"), "");
    let heads = r#""proposal", "mandate", "uses", "audit""#;
    let invented = repository(&schema("kind", heads));
    for (contract, field, words) in [
        ("two", "kind", heads),
        ("three", "kind", "\"person\", \"audit\""),
        ("four", "kind", "\"person\", \"audit\""),
        ("five", "order", "\"first\", \"none\""),
        ("six", "order", "\"first\", \"none\""),
        ("seven", "order", "\"first\""),
        ("eight", "place", "\"read\""),
        ("nine", "place", "\"read\""),
    ] {
        let path = format!("contracts/schemas/invented.{contract}-1.schema.json");
        invented.write(&[(&path, &schema(field, words))]);
    }
    write_types(&invented.repository).unwrap();
    for (contract, field, of) in [
        ("one", "kind", "crate::types::shared::HeadKind"),
        ("two", "kind", "crate::types::shared::HeadKind"),
        ("four", "kind", "crate::types::shared::StreamKind"),
        ("six", "order", "crate::types::shared::RestoreOrder"),
        ("seven", "order", "SevenOrder"),
        ("nine", "place", "crate::types::shared::RestorePlace"),
    ] {
        let code = invented.repository.read(&ONE.replace("one", contract));
        let code = code.unwrap();
        assert!(code.contains(&format!("pub {field}: {of},")), "{code}");
    }
}

/// A contract that goes whole inside another one is the same type, and one that is not the same is another.
#[test]
fn con_1_3_a_contract_inside_another_is_its_own_type() {
    let inner = object(
        &format!(
            "{{\"contract\": {{\"const\": \"invented.two\"}}, \"contract_version\": {VERSION}, \"a\": {{\"type\": \"integer\", \"minimum\": 1, \"maximum\": 6}}}}"
        ),
        "",
    );
    let without_head = |schema: &str| {
        let mut schema: serde_json::Value = serde_json::from_str(schema).unwrap();
        let words = schema.as_object_mut().unwrap();
        words.retain(|word, _| word != "$schema" && word != "title");
        schema.to_string()
    };
    let outer = |inside: &str| {
        let either = format!("{{\"oneOf\": [{{\"type\": \"null\"}}, {inside}]}}");
        object(&format!("{{\"two\": {either}}}"), "")
    };
    for (inside, of) in [
        (inner.clone(), "Option<crate::types::two_1::Two>"),
        (inner.replace("6", "7"), "Option<OneTwo>"),
    ] {
        let invented = repository(&outer(&without_head(&inside)));
        invented.write(&[("contracts/schemas/invented.two-1.schema.json", &inner)]);
        write_types(&invented.repository).unwrap();
        let code = invented.repository.read(ONE).unwrap();
        assert!(code.contains(&format!("pub two: {of},")), "{code}");
        assert_eq!(code.contains("pub struct OneTwo {"), of.contains("OneTwo"));
    }
}
