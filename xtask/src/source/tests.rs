use super::{Kind, Source};
use crate::tests::invented::source;

fn words(source: &Source) -> Vec<&str> {
    source
        .tokens
        .iter()
        .map(|token| token.text.as_str())
        .collect()
}

#[test]
fn comments_texts_and_characters_are_not_words() {
    let read = source(
        "crates/a/src/lib.rs",
        "// fn one\n/* fn /* two */ fn */ let a = \"fn \\\" three\"; let b: &'a u8 = '\\''; let c = br##\"fn \"# four\"##; r#type",
    );
    let functions = read
        .tokens
        .iter()
        .filter(|one| one.kind == Kind::Word && one.text == "fn");
    assert_eq!(functions.count(), 0);
    assert_eq!(words(&read).last(), Some(&"type"));
    assert!(words(&read).contains(&"'a"));
    assert!(words(&read).contains(&"fn \"# four"));
}

#[test]
fn a_text_that_never_ends_ends_with_the_file() {
    assert_eq!(words(&source("a.rs", "\"open")), ["open"]);
    assert_eq!(words(&source("a.rs", "a /* open")), ["a"]);
    assert_eq!(words(&source("a.rs", "r\"open")), ["open"]);
}

#[test]
fn only_what_is_of_a_test_is_marked() {
    let read = source(
        "crates/a/src/lib.rs",
        "fn one() {}\n#[cfg(test)]\nmod tests {\n    fn two() {}\n}\n#[cfg(not(test))]\nfn three() {}\n#[test]\n#[ignore]\nfn four() {\n}\n",
    );
    let product: Vec<_> = read
        .functions()
        .iter()
        .filter(|one| !one.test)
        .map(|one| one.name)
        .collect();
    assert_eq!(product, ["one", "three"]);
    assert_eq!(read.lines_without_tests(), 3);
    assert_eq!(
        source("crates/a/src/a/tests.rs", "fn one() {}").lines_without_tests(),
        0
    );
    assert_eq!(source("crates/a/src/lib.rs", "").lines_without_tests(), 0);
}

#[test]
fn a_function_has_its_lines_and_who_may_call_it() {
    let read = source(
        "crates/a/src/lib.rs",
        "pub(crate) const fn one(a: u8) -> u8 {\n    a\n}\nfn two() {}\npub trait Three {\n    fn four(&self);\n}\ntrait Five { fn six(&self); }\npub fn seven<T>(t: [u8; 2]) where T: Copy {\n}\n",
    );
    let told: Vec<_> = read
        .functions()
        .iter()
        .map(|one| (one.name, one.lines, one.public))
        .collect();
    assert_eq!(
        told,
        [
            ("one", 3, true),
            ("two", 1, false),
            ("four", 1, true),
            ("six", 1, false),
            ("seven", 2, true)
        ]
    );
}
