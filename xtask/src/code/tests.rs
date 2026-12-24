use super::{
    check_discards, check_forms, check_globals, check_manifests, check_parameters, check_queues,
    check_size,
};
use crate::architecture::SizeException;
use crate::tests::invented::{assert_one, page, source};

const PATH: &str = "crates/nucifraga-store/src/lib.rs";

fn exception(function: Option<&str>, reason: &str) -> SizeException {
    SizeException {
        file: PATH.to_owned(),
        function: function.map(str::to_owned),
        reason: reason.to_owned(),
    }
}

fn function(lines: usize) -> String {
    let body = "    call();\n".repeat(lines.saturating_sub(2));
    format!("fn long() {{\n{body}}}\n")
}

#[test]
fn eng_1_1_a_file_of_401_lines_is_refused_unless_it_is_in_the_list() {
    let file = |lines| [source(PATH, &"struct A;\n".repeat(lines))];
    assert!(check_size(&file(400), &[]).is_empty());
    assert_one(&check_size(&file(401), &[]), &["ENG-1.1", PATH, "401"]);
    assert!(check_size(&file(401), &[exception(None, "generated")]).is_empty());
    assert!(check_size(&file(600), &[exception(None, "generated")]).is_empty());
    assert_one(
        &check_size(&file(601), &[exception(None, "generated")]),
        &["ENG-1.1", PATH, "601"],
    );
}

#[test]
fn eng_1_1_a_function_of_51_lines_is_refused_unless_it_is_in_the_list() {
    let file = |lines| [source(PATH, &function(lines))];
    assert!(check_size(&file(50), &[]).is_empty());
    assert_one(
        &check_size(&file(51), &[]),
        &["ENG-1.1", "lib.rs:1", "`long`", "51"],
    );
    assert!(check_size(&file(51), &[exception(Some("long"), "a table")]).is_empty());
    assert_one(
        &check_size(&file(51), &[exception(Some("other"), "a table")]).split_off(1),
        &["does not exist"],
    );
}

#[test]
fn eng_1_1_an_exception_without_a_reason_or_without_its_file_is_refused() {
    let file = [source(PATH, &function(51))];
    assert_one(
        &check_size(&file, &[exception(Some("long"), " ")]),
        &["ENG-1.1", "without a reason"],
    );
    assert_one(
        &check_size(&[], &[exception(None, "a table")]),
        &["ENG-1.1", "does not exist"],
    );
}

#[test]
fn eng_1_1_the_lines_of_tests_are_not_counted() {
    let tests = format!(
        "struct A;\n#[cfg(test)]\nmod tests {{\n{}}}\n",
        function(500)
    );
    assert!(check_size(&[source(PATH, &tests)], &[]).is_empty());
}

#[test]
fn eng_1_3_a_bool_in_a_public_parameter_is_refused() {
    for code in [
        "pub fn open(path: &str, force: bool) {}",
        "pub(crate) fn open(force: Option<bool>) {}",
        "pub trait Door { fn open(&self, force: bool); }",
    ] {
        assert_one(
            &check_parameters(&[source(PATH, code)]),
            &["ENG-1.3", PATH, "`open`"],
        );
    }
    for code in [
        "fn open(force: bool) {}",
        "pub fn is_open(&self) -> bool { true }",
        "pub fn any(test: impl Fn(u8) -> bool) {}",
        "#[cfg(test)]\nmod tests { pub fn open(force: bool) {} }",
    ] {
        assert!(check_parameters(&[source(PATH, code)]).is_empty(), "{code}");
    }
}

#[test]
fn eng_1_6_a_channel_or_a_queue_without_a_maximum_is_refused() {
    for code in [
        "fn a() { let b = std::sync::mpsc::channel(); }",
        "fn a() { let b = mpsc::channel::<Vec<u8>>(); }",
        "fn a() { let b = tokio::sync::mpsc::unbounded_channel(); }",
        "fn a() { let b = VecDeque::new(); }",
        "fn a() { let b = VecDeque::<u8>::default(); }",
        "fn a() { let b = BinaryHeap::new(); }",
    ] {
        assert_one(
            &check_queues(&[source(PATH, code)]),
            &["ENG-1.6", PATH, "maximum"],
        );
    }
    for code in [
        "fn a() { let b = std::sync::mpsc::sync_channel(8); }",
        "fn a() { let b = tokio::sync::mpsc::channel(MAXIMUM); }",
        "fn a() { let b = tokio::sync::oneshot::channel(); }",
        "fn a() { let b = VecDeque::with_capacity(MAXIMUM); }",
    ] {
        assert!(check_queues(&[source(PATH, code)]).is_empty(), "{code}");
    }
}

#[test]
fn eng_1_12_a_global_that_changes_is_refused() {
    for code in [
        "static mut COUNT: u8 = 0;",
        "static COUNT: AtomicUsize = AtomicUsize::new(0);",
        "pub static STATE: std::sync::Mutex<u8> = Mutex::new(0);",
        "static ONCE: OnceLock<u8> = OnceLock::new();",
        "thread_local! { }",
    ] {
        assert_one(&check_globals(&[source(PATH, code)]), &["ENG-1.12", PATH]);
    }
    for code in [
        "static NAMES: [&str; 1] = [\"Mutex\"];",
        "fn a(b: &'static Mutex<u8>) {}",
        "#[cfg(test)]\nstatic COUNT: AtomicUsize = AtomicUsize::new(0);",
    ] {
        assert!(check_globals(&[source(PATH, code)]).is_empty(), "{code}");
    }
}

const GOOD: &str = "[lints]\nworkspace = true\n[dependencies]\nserde = { workspace = true }\nnucifraga-ports = { path = \"../nucifraga-ports\" }\n";

/// The findings of the `Cargo.toml` of a crate with this besides.
fn manifest(more: &str) -> Vec<crate::finding::Finding> {
    check_manifests(&[page(
        "crates/nucifraga-store/Cargo.toml",
        &format!("{more}\n{GOOD}"),
    )])
}

#[test]
fn tec_1_3_a_crate_without_the_lints_of_the_workspace_is_refused() {
    let path = "crates/nucifraga-store/Cargo.toml";
    assert!(manifest("").is_empty());
    for content in [
        "[package]\nname = \"a\"",
        "[lints.rust]\nunused = \"allow\"",
    ] {
        assert_one(
            &check_manifests(&[page(path, content)]),
            &["TEC-1.3", path, "lints"],
        );
    }
    assert_one(&check_manifests(&[page(path, "{")]), &["TEC-1.3", path]);
    assert!(check_manifests(&[page("Cargo.toml", "")]).is_empty());
}

#[test]
fn tec_1_3_a_configuration_that_changes_how_the_code_is_checked_is_refused() {
    for (path, content) in [
        (
            ".cargo/config.toml",
            "[build]\nrustflags = [\"--cap-lints\", \"allow\"]",
        ),
        (".cargo/config", "[alias]"),
        ("crates/nucifraga-store/.cargo/config.toml", ""),
        (
            "crates/nucifraga-store/rustfmt.toml",
            "disable_all_formatting = true",
        ),
        ("rustfmt.toml", ""),
        ("xtask/clippy.toml", ""),
        (".clippy.toml", ""),
        ("Cargo.toml", "[profile.dev]\nrustflags = [\"-Awarnings\"]"),
    ] {
        assert_one(&check_manifests(&[page(path, content)]), &["TEC-1.3", path]);
    }
    assert!(
        check_manifests(&[
            page(".cargo/config.toml", "[alias]\na = \"b\""),
            page("clippy.toml", "")
        ])
        .is_empty()
    );
}

#[test]
fn tst_1_1_a_target_outside_the_suite_is_refused() {
    for target in [
        "[lib]\ntest = false",
        "[[bin]]\nname = \"a\"\ntest = false",
        "[[test]]\nname = \"a\"\nharness = false",
    ] {
        assert_one(&manifest(target), &["TST-1.1", "nucifraga-store"]);
    }
    for key in ["autotests", "autobins", "autobenches", "autoexamples"] {
        assert_one(
            &manifest(&format!("[package]\nname = \"a\"\n{key} = false")),
            &["TST-1.1", key],
        );
    }
    assert!(manifest("[[bench]]\nname = \"a\"\nharness = false").is_empty());
}

#[test]
fn tec_2_1_a_crate_takes_its_libraries_from_the_workspace() {
    for more in [
        "[dev-dependencies]\nhyper = \"=1.0.0\"",
        "[target.'cfg(unix)'.dependencies]\nhyper = { version = \"=1.0.0\" }",
        "[build-dependencies]\nhyper = { path = \"a\", version = \"=1.0.0\" }",
    ] {
        assert_one(&manifest(more), &["TEC-2.1", "`hyper`"]);
    }
}

#[test]
fn arc_2_2_a_crate_gives_no_feature_to_the_library_of_the_time_zones() {
    let manifest = |more: &str| {
        let content = format!("{more}\n[lints]\nworkspace = true\n");
        check_manifests(&[page("crates/nucifraga-store/Cargo.toml", &content)])
    };
    for more in [
        "[dependencies]\njiff = { workspace = true, features = [\"tzdb-zoneinfo\"] }",
        "[dependencies.jiff]\nworkspace = true\nfeatures = [\"tz-system\"]",
        "[dependencies]\njiff = { workspace = true, default-features = true }",
        "[target.'cfg(unix)'.dependencies]\njiff = { workspace = true, features = [\"tzdb-zoneinfo\"] }",
        "[dev-dependencies]\njiff = { workspace = true, features = [\"tzdb-zoneinfo\"] }",
        "[dependencies]\njiff.workspace = true\n[features]\nzones = [\"jiff/tzdb-zoneinfo\"]",
        "[dependencies]\njiff.workspace = true\n[features]\nzones = [\"jiff?/tzdb-zoneinfo\"]",
    ] {
        assert_one(
            &manifest(more),
            &["ARC-2.2", "nucifraga-store", "`jiff`", "system"],
        );
    }
    for more in [
        "[dependencies]\njiff.workspace = true",
        "[dependencies]\njiff = { workspace = true }\n[features]\nextra = []",
        "[dependencies]\nserde = { workspace = true, features = [\"derive\"] }",
    ] {
        assert!(manifest(more).is_empty(), "{more}");
    }
}

#[test]
fn tec_4_1_a_library_is_not_replaced_by_another_code() {
    for (content, name) in [
        (
            "[patch.crates-io]\nzeroize = { path = \"vendor/zeroize\" }",
            "[patch]",
        ),
        (
            "[replace]\n\"zeroize:1.9.2\" = { path = \"a\" }",
            "[replace]",
        ),
    ] {
        assert_one(
            &check_manifests(&[page("Cargo.toml", content)]),
            &["TEC-4.1", name],
        );
    }
}

/// The only finding of a file with this code.
fn assert_form(code: &str, words: &[&str]) {
    assert_one(&check_forms(&[source(PATH, code)]), words);
}

#[test]
fn tec_1_3_a_line_that_silences_a_check_is_refused() {
    for code in [
        "#[allow(clippy::unwrap_used)]\nfn a() {}",
        "#![allow(dead_code)]",
        "#[expect(dead_code, reason = \"later\")]\nfn a() {}",
        "#[cfg_attr(unix, allow(dead_code))]\nfn a() {}",
        "#[cfg_attr(all(), doc = \"]\", allow(clippy::unwrap_used))]\nfn a() {}",
        "#[cfg_attr(all(), doc(alias = [\"a\"]), warn(unused))]\nfn a() {}",
        "macro_rules! a { ($word:ident) => { #[$word(clippy::unwrap_used)] fn b() {} } }",
    ] {
        assert_form(code, &["TEC-1.3", "lib.rs:1"]);
    }
    let innocent =
        "#[doc = \"allow(\"]\n#[derive(Debug)]\nstruct A;\nfn allow(b: u8) { c.expect(1); }";
    assert!(check_forms(&[source(PATH, innocent)]).is_empty());
}

#[test]
fn eng_1_16_code_from_another_place_is_refused() {
    for code in [
        "include!(\"clock.inc\");",
        "#[path = \"../../nucifraga-models/src/ask.rs\"]\nmod ask;",
        "#[cfg_attr(unix, path = \"a.rs\")]\nmod ask;",
        "#!/invented \"\nfn a() {}",
    ] {
        assert_form(code, &["ENG-1.16", "lib.rs:1"]);
    }
    let innocent = "#![forbid(unsafe_code)]\nconst A: &str = include_str!(\"a.toml\");";
    assert!(check_forms(&[source(PATH, innocent)]).is_empty());
}

#[test]
fn tst_1_1_a_test_that_is_left_out_is_refused() {
    for code in [
        "#[test]\n#[ignore]\nfn a() {}",
        "#[test]\n#[ignore = \"later\"]\nfn a() {}",
        "#[cfg_attr(unix, ignore)]\n#[test]\nfn a() {}",
    ] {
        assert_eq!(check_forms(&[source(PATH, code)]).len(), 1, "{code}");
    }
    for code in [
        "#[cfg(any())]\nmod tests {}",
        "#[cfg(false)]\nfn a() {}",
        "#[cfg(not(true))]\nfn a() {}",
        "#[cfg(all())]\nfn a() {}",
    ] {
        assert_form(code, &["ENG-1.8", "never changes"]);
    }
    assert_form("#[rustfmt::skip]\nfn a() {}", &["ENG-1.1", "format"]);
}

#[test]
fn eng_1_3_the_parameters_are_those_after_the_types() {
    for code in [
        "pub fn run<F: Fn(u8)>(call: F, loud: bool) {}",
        "pub fn run<F: Fn(u8) -> u8>(call: F, loud: bool) {}",
    ] {
        assert_one(
            &check_parameters(&[source(PATH, code)]),
            &["ENG-1.3", "`run`"],
        );
    }
}

#[test]
fn eng_1_4_a_result_thrown_away_by_its_place_is_refused() {
    for code in [
        "fn a() { _ = save(); }",
        "fn a() { one(); _ = if b { save() } else { c() }; }",
        "fn a() { drop(std::fs::remove_file(b)); }",
    ] {
        assert_one(&check_discards(&[source(PATH, code)]), &["ENG-1.4", PATH]);
    }
    for code in [
        "fn a() { select! { _ = stop.wait() => {} } }",
        "fn a() { match b { _ => {} } }",
        "fn a() { let _guard = lock(); }",
        "fn a() { let guard = lock(); drop(guard); }",
    ] {
        assert!(check_discards(&[source(PATH, code)]).is_empty(), "{code}");
    }
}
