use super::{Kind, Source, check_reached, sources};
use crate::tests::invented::{assert_one, page, source};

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

/// The names of the functions that are of the product.
fn product(code: &str) -> Vec<String> {
    let read = source("crates/a/src/lib.rs", code);
    let functions = read.functions();
    functions
        .iter()
        .filter(|one| !one.test)
        .map(|one| one.name.to_owned())
        .collect()
}

#[test]
fn eng_1_1_only_what_only_the_tests_have_is_left_out() {
    let code = "fn one() {}\n#[cfg(test)]\nmod tests {\n    fn two() {}\n}\nfn three() {}\n";
    assert_eq!(product(code), ["one", "three"]);
    assert_eq!(source("crates/a/src/lib.rs", code).lines_without_tests(), 2);
    for condition in [
        "any(test, unix)",
        "all(test, unix)",
        "not(test)",
        "any(test, feature = \"a\")",
    ] {
        assert_eq!(
            product(&format!("#[cfg({condition})]\nfn one() {{}}")),
            ["one"],
            "{condition}"
        );
    }
    assert_eq!(
        product("enum A {\n    B,\n    #[cfg(test)]\n    C\n}\nfn one() {}"),
        ["one"]
    );
    assert_eq!(
        product("struct A {\n    #[cfg(test)]\n    b: u8,\n    c: u8,\n}\nfn one() {}"),
        ["one"]
    );
    assert_eq!(
        product("#[cfg(test)]\n#[derive(Debug)]\nstruct A { b: [u8; 2] }\nfn one() {}"),
        ["one"]
    );
}

#[test]
fn eng_1_1_a_file_is_a_test_only_if_tests_alone_bring_it() {
    let pages = [
        page(
            "crates/a/src/lib.rs",
            "#[cfg(test)]\nmod tests;\nmod benches;\nmod b;",
        ),
        page("crates/a/src/tests.rs", "mod inner;\nmod shared;"),
        page("crates/a/src/tests/inner.rs", "fn a() {}"),
        page("crates/a/src/tests/shared.rs", "fn a() {}"),
        page("crates/a/src/benches/mod.rs", "fn a() {}"),
        page("crates/a/src/b.rs", "mod c;"),
        page("crates/a/src/b/c.rs", "fn a() {}"),
        page("crates/a/tests/whole.rs", "fn a() {}"),
    ];
    let sources = sources(&pages, &[]);
    let tests: Vec<_> = sources
        .iter()
        .filter(|one| one.tokens.iter().all(|token| token.test))
        .map(|one| one.path.as_str())
        .collect();
    assert_eq!(
        tests,
        [
            "crates/a/src/tests.rs",
            "crates/a/src/tests/inner.rs",
            "crates/a/src/tests/shared.rs",
            "crates/a/tests/whole.rs"
        ]
    );
    assert!(check_reached(&sources).is_empty());
}

#[test]
fn eng_1_8_a_file_that_nobody_builds_is_refused() {
    let pages = [
        page("crates/a/src/lib.rs", "mod b;"),
        page("crates/a/src/b.rs", ""),
        page("crates/a/src/c.rs", ""),
        page("verify/src/main.rs", "mod b;"),
        page("verify/src/b.rs", ""),
        page("verify/tests/program.rs", ""),
    ];
    assert_one(
        &check_reached(&sources(&pages, &[])),
        &["ENG-1.8", "crates/a/src/c.rs"],
    );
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

#[test]
fn eng_1_1_the_end_of_a_function_is_not_in_its_types() {
    let body = "    a();\n".repeat(80);
    for head in [
        "pub fn long(a: &[u8]) -> [u8; 32]",
        "pub fn long<F: Fn(u8) -> [u8; 2]>(a: F)",
        "pub fn long<T>(a: T) -> u8 where T: Fn([u8; 2]) -> [u8; 3]",
    ] {
        let read = source("crates/a/src/lib.rs", &format!("{head} {{\n{body}}}\n"));
        let functions = read.functions();
        assert_eq!(
            (functions[0].name, functions[0].lines),
            ("long", 82),
            "{head}"
        );
    }
}

#[test]
fn cin_1_1_a_test_proves_only_if_the_suite_runs_it() {
    let proves = |code: &str| source("crates/a/src/tests.rs", code).functions()[0].proves;
    for code in [
        "#[test]\nfn a() {}",
        "#[tokio::test(start_paused = true)]\nasync fn a() {}",
        "#[test]\n#[should_panic]\nfn a() {}",
    ] {
        assert!(proves(code), "{code}");
    }
    for code in [
        "fn a() {}",
        "#[cfg(any())]\n#[test]\nfn a() {}",
        "#[cfg_attr(unix, test)]\nfn a() {}",
        "#[doc = \"test\"]\nfn a() {}",
    ] {
        assert!(!proves(code), "{code}");
    }
}

#[test]
fn cin_1_1_a_test_inside_a_module_with_a_condition_proves_nothing() {
    let proves = |code: &str| source("crates/a/src/tests.rs", code).functions()[0].proves;
    assert!(proves(
        "#[cfg(test)]\npub(crate) mod t {\n    #[test]\n    fn a() {}\n}"
    ));
    assert!(proves("#[cfg(unix)]\nmod t {}\n#[test]\nfn a() {}"));
    for condition in ["feature = \"extra\"", "unix", "all(test, unix)"] {
        let code = format!(
            "#[cfg({condition})]\npub(crate) mod t {{\n    mod u {{\n        #[test]\n        fn a() {{}}\n    }}\n}}"
        );
        assert!(!proves(&code), "{condition}");
        let pages = [
            page(
                "crates/a/src/lib.rs",
                &format!("#[cfg({condition})]\nmod t;"),
            ),
            page("crates/a/src/t.rs", "#[test]\nfn a() {}"),
        ];
        assert!(
            !sources(&pages, &[])[1].functions()[0].proves,
            "{condition}"
        );
    }
}

#[test]
fn eng_1_8_a_file_is_found_where_cargo_and_the_compiler_look() {
    let pages = [
        page(
            "crates/a/src/lib.rs",
            "mod one {\n    mod two;\n}\nmod three;",
        ),
        page("crates/a/src/one/two.rs", ""),
        page("crates/a/src/three.rs", "mod four {\n    mod five;\n}"),
        page("crates/a/src/three/four/five.rs", ""),
        page("crates/a/src/bin/six/main.rs", "mod seven;"),
        page("crates/a/src/bin/six/seven.rs", ""),
    ];
    assert!(check_reached(&sources(&pages, &[])).is_empty());
}
