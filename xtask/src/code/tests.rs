use super::{
    check_discards, check_globals, check_inheritance, check_parameters, check_queues,
    check_silenced, check_size,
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

#[test]
fn tec_1_3_a_crate_without_the_lints_of_the_workspace_is_refused() {
    let path = "crates/nucifraga-store/Cargo.toml";
    assert_one(
        &check_inheritance(&[page(path, "[package]\nname = \"a\"")]),
        &["TEC-1.3", path],
    );
    assert_one(
        &check_inheritance(&[page(path, "[lints.rust]\nunused = \"allow\"")]),
        &["TEC-1.3", path],
    );
    assert!(
        check_inheritance(&[
            page(path, "[lints]\nworkspace = true"),
            page("Cargo.toml", "")
        ])
        .is_empty()
    );
}

#[test]
fn tec_1_3_a_line_that_silences_a_check_is_refused() {
    for code in [
        "#[allow(clippy::unwrap_used)]\nfn a() {}",
        "#![allow(dead_code)]",
        "#[expect(dead_code, reason = \"later\")]\nfn a() {}",
        "#[cfg_attr(unix, allow(dead_code))]\nfn a() {}",
    ] {
        assert_one(
            &check_silenced(&[source(PATH, code)]),
            &["TEC-1.3", "lib.rs:1"],
        );
    }
    let innocent =
        "#[doc = \"allow(\"]\n#[derive(Debug)]\nstruct A;\nfn allow(b: u8) { c.expect(1); }";
    assert!(check_silenced(&[source(PATH, innocent)]).is_empty());
}

#[test]
fn eng_1_4_a_result_thrown_away_by_its_place_is_refused() {
    for code in [
        "fn a() { _ = save(); }",
        "fn a() { one(); _ = if b { save() } else { c() }; }",
    ] {
        assert_one(&check_discards(&[source(PATH, code)]), &["ENG-1.4", PATH]);
    }
    for code in [
        "fn a() { select! { _ = stop.wait() => {} } }",
        "fn a() { match b { _ => {} } }",
        "fn a() { let _guard = lock(); }",
    ] {
        assert!(check_discards(&[source(PATH, code)]).is_empty(), "{code}");
    }
}
