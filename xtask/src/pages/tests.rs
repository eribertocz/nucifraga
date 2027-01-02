use super::{
    check_catalogs, check_citations, check_language, check_links, check_names, check_required,
    check_secrets, check_secrets_of_history, compare_texts, defined_rules, missing_texts,
};
use crate::repository::Page;
use crate::tests::invented::{Invented, assert_one, page, told};
use crate::tests::whole::{ENGLISH, SPANISH, TEXTS, whole};

const PATH: &str = "docs/page.md";

/// The pages of the specification that define these rules.
fn specification() -> Page {
    page(
        "spec/a.md",
        "## ENG-1 Code\n\n- **ENG-1.1.** One.\n| **PRI-3** | Three |\n",
    )
}

#[test]
fn cin_1_4_a_rule_that_does_not_exist_is_refused() {
    let rules = defined_rules(&[specification()]);
    assert_eq!(
        rules.iter().collect::<Vec<_>>(),
        ["ENG-1", "ENG-1.1", "PRI-3"]
    );
    let missing = format!("{}-9.9", "ENG");
    let line = format!("See ENG-1.1, PRI-3 (AES-256, ISO-8601)\nand `{missing}`.");
    assert_one(
        &check_citations(&[page(PATH, &line)], &rules),
        &["CIN-1.4", "docs/page.md:2", &missing],
    );
    let test = format!("{}-1.10", "ENG");
    assert_one(&check_citations(&[page(PATH, &test)], &rules), &[&test]);
    assert!(check_citations(&[page("spec/b.md", &missing)], &rules).is_empty());
    let of_others = format!("{}-24", "PRI");
    assert!(check_citations(&[page("tools/a.py", &of_others)], &rules).is_empty());
    assert_one(
        &check_citations(&[page("tools/a.py", &missing)], &rules),
        &[&missing],
    );
}

#[test]
fn cin_1_4_a_secret_is_refused_by_its_form() {
    for secret in secrets() {
        let content = format!("one\ntoken = \"{secret}\"\n");
        let findings = check_secrets(&[page(PATH, &content)]);
        assert_one(&findings, &["CIN-1.4", "docs/page.md:2", "secret"]);
    }
    let innocent = "https://someone@example.com https://a.b/c:d ftask-force_ghp ghp_ and sk-something-that-is-only-a-long-name-of-a-thing AKIA eyJ.eyJ.a";
    assert!(check_secrets(&[page(PATH, innocent)]).is_empty());
}

#[test]
fn eng_1_13_a_secret_that_is_found_is_never_shown() {
    for secret in secrets() {
        let findings = check_secrets(&[page(PATH, &secret)]);
        let shown = format!("{} {findings:?}", told(&findings)[0]);
        let body: String = secret
            .chars()
            .rev()
            .take(12)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        assert!(!shown.contains(&body), "a part of what was found is shown");
    }
}

/// Invented ones, made here so that this file holds none.
fn secrets() -> Vec<String> {
    let long = "a1B2".repeat(12);
    vec![
        format!("ghp_{long}"),
        format!("github_pat_{long}"),
        format!("sk-{long}"),
        format!("AKIA{}", "A1B2".repeat(4)),
        format!("eyJ{long}.eyJ{long}.{long}"),
        format!("xapp-{long}"),
        format!("hf_{long}"),
        format!("rk_live_{long}"),
        format!("key_ghp_{long}"),
        format!("https://someone:{long}{}example.com/a", "@"),
        format!("-----BEGIN {} KEY-----", "RSA PRIVATE"),
    ]
}

#[test]
fn cin_1_4_a_text_in_another_language_is_refused() {
    let spanish = ["Esto", "es", "una", "prueba", "que", "no", "pasa"].join(" ");
    let german = ["Das", "ist", "nicht", "gut"].join(" ");
    let cyrillic = String::from_iter(['\u{43f}', '\u{440}', '\u{438}']);
    for text in [&spanish, &german, &cyrillic] {
        assert_one(
            &check_language(&[page(PATH, &format!("One.\n{text}"))]),
            &["CIN-1.4", "docs/page.md:2", "English"],
        );
        let code = format!("// {text}");
        assert_eq!(
            check_language(&[page("crates/a/src/lib.rs", &code)]).len(),
            1
        );
        for path in [
            "exams/a.md",
            "crates/nucifraga/texts/es.toml",
            "docs/es/guide.md",
            "spec/reference/texts.md",
        ] {
            assert!(check_language(&[page(path, text)]).is_empty(), "{path}");
        }
        let quoted = format!(
            "The users' page says '{text}', \"{text}\", `{text}` and «{text}», and it's all."
        );
        assert!(check_language(&[page(PATH, &quoted)]).is_empty());
    }
}

#[test]
fn cin_1_4_a_text_that_is_not_in_both_catalogs_is_refused() {
    let english = page(
        "crates/nucifraga/texts/en.toml",
        "[route]\nhappened = \"One\"\nnext = \"Two\"",
    );
    let spanish = page(
        "crates/nucifraga/texts/es.toml",
        "[route]\nhappened = \"Uno\"",
    );
    let findings = check_catalogs(&[english, spanish]);
    assert_one(
        &findings,
        &["CIN-1.4", "en.toml", "`route.next`", "es.toml"],
    );

    let alone = page("crates/nucifraga/texts/es.json", "{\"a\": \"Uno\"}");
    assert_one(&check_catalogs(&[alone]), &["es.json", "`a`", "en.json"]);

    let empty = |language: &str| page(&format!("crates/a/{language}.json"), "{\"a\": \" \"}");
    assert_eq!(check_catalogs(&[empty("en"), empty("es")]).len(), 2);
    let verifier = page("verify/src/texts/es.json", "{\"a\": \"Uno\"}");
    assert_one(&check_catalogs(&[verifier]), &["verify/", "`a`"]);
    let broken = page("crates/a/en.json", "{");
    assert_one(&check_catalogs(&[broken]), &["crates/a/en.json"]);
}

/// What is told of the texts with one thing changed in a file.
fn texts((path, content): (&str, &str), from: &str, to: &str) -> Vec<String> {
    assert!(content.contains(from), "{from}");
    let invented = Invented::new(&[TEXTS, ENGLISH, SPANISH]);
    invented.write(&[(path, &content.replacen(from, to, 1))]);
    let differences = compare_texts(&invented.repository, &[]).unwrap();
    let differences: Vec<_> = differences.into_iter().map(|one| one.finding).collect();
    told(&differences)
}

#[test]
fn txt_1_4_the_texts_of_every_table_are_compared() {
    assert_eq!(texts(TEXTS, "One.", "One."), [""; 0]);
    for (said, key) in [
        ("Uno.", "nuc_a.one-thing-new.happened"),
        ("Dos.", "nuc_a.one-thing-new.next"),
        ("Tres.", "nuc_b.happened"),
        ("Cuatro.", "check.ok"),
        ("\"ruta\"", "admitted.server.port"),
        ("Cinco", "argument.new-key-file"),
    ] {
        let differences = texts(TEXTS, said, "Other");
        assert!(
            differences.len() == 1
                && differences[0].starts_with(SPANISH.0)
                && differences[0].contains(&format!("`{key}`"))
                && differences[0].contains("(TXT-1.4)"),
            "{differences:?}"
        );
    }
}

#[test]
fn txt_1_4_a_text_with_another_key_is_missing_there_and_is_too_many_here() {
    let differences = texts(ENGLISH, "ok =", "other =");
    assert!(
        differences.len() == 2
            && differences[0].contains("it does not have `check.ok`")
            && differences[1].contains("it has `check.other`"),
        "{differences:?}"
    );
}

/// It has those of the verification, and of the others those that it can give.
#[test]
fn txt_1_4_a_text_of_the_separate_verifier_is_that_of_the_page() {
    const VERIFIER: [&str; 2] = ["verify/src/texts/en.json", "verify/src/texts/es.json"];
    let page = TEXTS.1.replace(
        "| `check.ok` |",
        "| `audit.ok` | Seven. | Siete. |\n| `check.ok` |",
    );
    let program = [ENGLISH, SPANISH]
        .map(|(path, texts)| (path, texts.to_owned() + "[audit]\nok = \"Seven.\"\n"));
    let against = |english: &str, spanish: &str| {
        let invented = Invented::new(&[(TEXTS.0, &page)]);
        for (path, texts) in &program {
            let texts = texts.replace(
                "Seven.",
                if path.ends_with("es.toml") {
                    "Siete."
                } else {
                    "Seven."
                },
            );
            invented.write(&[(path, &texts)]);
        }
        invented.write(&[(VERIFIER[0], english), (VERIFIER[1], spanish)]);
        let files = [VERIFIER[0].to_owned()];
        let differences = compare_texts(&invented.repository, &files).unwrap();
        let differences = differences.into_iter();
        let told = differences.map(|one| (one.finding.to_string(), one.touched));
        told.collect::<Vec<_>>()
    };
    let good = [
        "{\"audit.ok\": \"Seven.\", \"nuc_b.happened\": \"Three.\"}",
        "{\"audit.ok\": \"Siete.\", \"nuc_b.happened\": \"Tres.\"}",
    ];
    assert_eq!(against(good[0], good[1]), []);
    for (from, to, words, stops) in [
        ("Seven.", "Eight.", "`audit.ok` is not", true),
        ("Three.", "Four.", "`nuc_b.happened` is not", true),
        ("audit.ok", "nuc_b.next", "`audit.ok`", false),
    ] {
        let told = against(&good[0].replace(from, to), good[1]);
        let found = told.iter().find(|(told, _)| told.contains(words));
        let (told, stopped) = found.unwrap();
        assert!(told.starts_with(VERIFIER[0]) && *stopped == stops, "{told}");
    }
}

/// Passed over, a text would be compared with nothing.
#[test]
fn txt_1_4_a_table_that_cannot_be_read_is_never_passed_over() {
    let row = "| `check.ok` | Four. | Cuatro. |";
    for (from, to, words) in [
        (row, "| `check.ok` | Four. |", "check.ok"),
        (row, "| check.ok | Four. | Cuatro. |", "check.ok"),
        (
            "| `server.port` | 0.1 |",
            "| `server.port` |",
            "server.port",
        ),
        (row, &format!("{row}\n{row}"), "twice"),
        (TEXTS.1, "## TXT-2 Errors\n", "no table"),
    ] {
        let invented = Invented::new(&[ENGLISH, SPANISH]);
        invented.write(&[(TEXTS.0, &TEXTS.1.replacen(from, to, 1))]);
        let problem = compare_texts(&invented.repository, &[]).err();
        let problem = problem.unwrap().to_string();
        assert!(problem.contains(words), "{words}: {problem}");
    }
}

/// The page with the tables of two later versions: a text of each table takes the place of one above, and another is new.
fn with_later() -> String {
    format!(
        "{}
**From 0.2,** these; one that is also above takes its place:

| From 0.2: code, case | Part | English | Spanish |
|---|---|---|---|
| `NUC_A`, one thing, new | happened | One, later. | Uno, luego. |
| | next | Two. | Dos. |
| `NUC_C` | happened | Six. | Seis. |

**From 0.2,** these:

| From 0.2: key | English | Spanish |
|---|---|---|
| `check.ok` | Four, later. | Cuatro, luego. |

**From 0.10,** these:

| From 0.10: key | English | Spanish |
|---|---|---|
| `check.ok` | Four, much later. | Cuatro, mucho luego. |
",
        TEXTS.1
    )
}

/// What a change that touches the catalogs is told, and whether each thing stops it.
fn against_later(english: &str) -> Vec<(String, bool)> {
    let invented = Invented::new(&[SPANISH]);
    invented.write(&[(TEXTS.0, &with_later()), (ENGLISH.0, english)]);
    let differences = compare_texts(&invented.repository, &[ENGLISH.0.to_owned()]).unwrap();
    let differences = differences
        .into_iter()
        .map(|one| (one.finding.to_string(), one.touched));
    differences
        .filter(|(told, _)| told.starts_with(ENGLISH.0))
        .collect()
}

#[test]
fn txt_1_4_what_a_later_version_brings_is_told_and_stops_nothing() {
    let told = against_later(ENGLISH.1);
    assert_eq!(told.len(), 3, "{told:?}");
    for ((told, stops), words) in told.iter().zip([
        ["`check.ok`", "still", "0.10"],
        ["`nuc_a.one-thing-new.happened`", "still", "0.2"],
        ["`nuc_c.happened`", "does not have", "spec/"],
    ]) {
        assert!(
            !stops && words.iter().all(|word| told.contains(word)),
            "{told}"
        );
    }
}

#[test]
fn txt_1_4_a_text_is_that_of_any_of_its_tables_and_no_other() {
    for good in ["Four, later.", "Four, much later."] {
        let told = against_later(&ENGLISH.1.replace("Four.", good));
        assert!(told.iter().all(|(_, stops)| !stops), "{told:?}");
    }
    let brought = ENGLISH
        .1
        .replace("Four.", "Four, much later.")
        .replace("One.", "One, later.")
        + "[nuc_c]\nhappened = \"Six.\"\n";
    assert_eq!(against_later(&brought), []);
    for (from, to, key) in [
        ("Four.", "Four, soon.", "`check.ok` is not"),
        ("One.", "Four.", "`nuc_a.one-thing-new.happened` is not"),
        ("ok =", "new = \"6\"\nok =", "it has `check.new`"),
    ] {
        let told = against_later(&ENGLISH.1.replacen(from, to, 1));
        let stops: Vec<_> = told.iter().filter(|(_, stops)| *stops).collect();
        assert!(stops.len() == 1 && stops[0].0.contains(key), "{told:?}");
    }
}

#[test]
fn txt_1_4_a_release_has_every_text_of_its_version_and_of_those_before() {
    let missing = |version: &str, english: &str| {
        let invented = Invented::new(&[SPANISH]);
        let page = with_later().replace(
            "| `new key file` | 0.1 |",
            "| `kid` | 0.3 | Eight | Ocho |\n| `new key file` | 0.1 |",
        );
        invented.write(&[(TEXTS.0, &page), (ENGLISH.0, english)]);
        let mut told = told(&missing_texts(&invented.repository, version).unwrap());
        told.retain(|one| one.starts_with(ENGLISH.0));
        told
    };
    assert_eq!(missing("0.1.7", ENGLISH.1), [""; 0]);
    let without = ENGLISH.1.replace("ok =", "other =");
    let one = missing("0.1.0", &without);
    assert!(one.len() == 1 && one[0].contains("`check.ok`") && one[0].contains("(TXT-1.4)"));
    let later = missing("0.2.0", ENGLISH.1);
    assert!(
        later.len() == 3
            && later[0].contains("`check.ok`")
            && later[1].contains("`nuc_a.one-thing-new.happened`")
            && later[2].contains("`nuc_c.happened`"),
        "{later:?}"
    );
    let ready = ENGLISH
        .1
        .replace("Four.", "Four, later.")
        .replace("One.", "One, later.")
        + "[nuc_c]\nhappened = \"Six.\"\n";
    assert_eq!(missing("0.2.0", &ready), [""; 0]);
    assert_eq!(missing("0.2.0-rc.1", &ready), [""; 0]);
    // An argument says since when it is, and 0.10 comes after 0.9.
    let next = missing("0.9.0", &ready);
    assert!(
        next.len() == 1 && next[0].contains("`argument.kid`"),
        "{next:?}"
    );
    assert_eq!(missing("0.10.0", &ready).len(), 2);
    assert!(missing_texts(&Invented::new(&[TEXTS]).repository, "one").is_err());
}

/// Passed over, its texts would be compared with nothing.
#[test]
fn txt_1_4_a_later_table_that_cannot_be_read_is_never_passed_over() {
    for (from, to, words) in [
        ("| From 0.2: key |", "| From 0.2: keys |", "From 0.2: keys"),
        ("| From 0.2: key |", "| From soon: key |", "From soon: key"),
        ("| From 0.2: key |", "| From 0.2 |", "From 0.2"),
        (
            "| Four, later. | Cuatro, luego. |",
            "| Four, later. |",
            "check.ok",
        ),
        ("From 0.10: key", "From 0.2: key", "twice"),
        (
            "| `new key file` | 0.1 |",
            "| `new key file` | now |",
            "new key file",
        ),
    ] {
        let page = with_later();
        assert!(page.contains(from), "{from}");
        let invented = Invented::new(&[ENGLISH, SPANISH]);
        invented.write(&[(TEXTS.0, &page.replacen(from, to, 1))]);
        let problem = compare_texts(&invented.repository, &[]).err();
        let problem = problem.unwrap().to_string();
        assert!(problem.contains(words), "{words}: {problem}");
    }
}

/// Catalogs that were moved are not catalogs without differences.
#[test]
fn txt_1_4_a_catalog_that_is_not_there_lacks_every_text() {
    let invented = Invented::new(&[TEXTS]);
    let differences = compare_texts(&invented.repository, &[]).unwrap();
    assert_eq!(differences.len(), 12);
}

#[test]
fn eng_2_2_a_link_that_goes_nowhere_is_refused() {
    let invented = Invented::new(&[
        (
            "docs/page.md",
            "# One thing: here\n[a](../README.md) [b](#one-thing-here) [c](https://example.com/x)",
        ),
        (
            "README.md",
            "[a](docs/page.md#one-thing-here)\n[b](docs/other.md)\n[c](docs/page.md#two)",
        ),
    ]);
    let findings = check_links(&invented.repository, &invented.repository.pages().unwrap());
    let told = told(&findings);
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told[0].starts_with("README.md:2: ") && told[0].contains("docs/other.md"));
    assert!(told[1].starts_with("README.md:3: ") && told[1].contains("#two"));
}

/// What is found in the smallest whole repository without this page or with another content.
fn required(changed: &str, content: Option<&str>) -> Vec<String> {
    let mut files = whole();
    files.retain(|(path, _)| *path != changed);
    files.extend(content.map(|content| (changed, content)));
    told(&check_required(&Invented::new(&files).repository).unwrap())
}

#[test]
fn eng_2_2_each_page_of_the_root_and_each_template_exists() {
    assert_eq!(required("", None), [""; 0]);
    for page in [
        "README.md",
        "CONTRIBUTING.md",
        "SECURITY.md",
        "CHANGELOG.md",
        "LICENSE",
        "NOTICES",
        ".github/ISSUE_TEMPLATE/failure.md",
    ] {
        let told = required(page, None);
        assert!(
            told.contains(&format!("{page}: it does not exist (ENG-2.2)")),
            "{told:?}"
        );
    }
}

#[test]
fn eng_2_1_the_page_of_the_agents_is_one_and_names_what_exists() {
    let names = "`.claude/handoff.md` `.claude/lessons.md` `cargo xtask check`";
    assert_eq!(required("AGENTS.md", Some(names)), [""; 0]);
    let told = required("AGENTS.md", Some(&format!("{names} `spec/none.md`")));
    assert_eq!(
        told,
        ["AGENTS.md: it names spec/none.md, which does not exist (ENG-2.1)"]
    );
    let told = required("AGENTS.md", Some(&format!("{names}{}", "\n".repeat(61))));
    assert_eq!(
        told,
        ["AGENTS.md: it has 61 lines, and a page has 60 (ENG-2.1)"]
    );
}

#[test]
fn flu_1_1_the_template_of_an_issue_has_its_rules_and_when_it_is_ready() {
    let told = required(".github/ISSUE_TEMPLATE/implementation.md", Some("## Files"));
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told.iter().all(|one| one.ends_with("(FLU-1.1)")));
}

#[test]
fn flu_1_6_the_template_of_an_issue_has_its_files() {
    let told = required(
        ".github/ISSUE_TEMPLATE/implementation.md",
        Some("## Rules ## Tests"),
    );
    assert_eq!(
        told,
        [".github/ISSUE_TEMPLATE/implementation.md: it does not say `## Files` (FLU-1.6)"]
    );
}

#[test]
fn flu_1_3_the_template_of_a_change_asks_for_the_reviews() {
    let told = required(".github/PULL_REQUEST_TEMPLATE.md", Some("## Reviews"));
    assert_eq!(told.len(), 1);
    assert!(told[0].contains("| Session | Commit | Result |") && told[0].contains("FLU-1.3"));
}

#[test]
fn flu_1_8_the_three_files_exist_and_are_named() {
    for page in ["AGENTS.md", ".claude/handoff.md", ".claude/lessons.md"] {
        let told = required(page, None);
        assert!(
            told.contains(&format!("{page}: it does not exist (FLU-1.8)")),
            "{told:?}"
        );
    }
    let told = required("AGENTS.md", Some("`.claude/handoff.md`"));
    assert_eq!(
        told,
        ["AGENTS.md: it does not say `.claude/lessons.md` (FLU-1.8)"]
    );
}

#[test]
fn flu_3_4_one_line_gives_everything_to_the_maintainer() {
    let owners = ".github/CODEOWNERS";
    assert!(required(owners, None)[0].contains("FLU-3.4"));
    for content in ["", "spec/ @somebody", "* @somebody\nxtask/ @other", "*"] {
        let told = required(owners, Some(content));
        assert!(
            told.len() == 1 && told[0].contains("FLU-3.4"),
            "{content}: {told:?}"
        );
    }
}

#[test]
fn cin_1_4_a_secret_beside_a_byte_that_is_not_text_is_found() {
    let invented = Invented::new(&[]);
    let mut content = format!("ghp_{}", "a1B2".repeat(12)).into_bytes();
    content.push(0xff);
    std::fs::write(invented.repository.root().join("a.txt"), content).unwrap();
    assert!(invented.repository.pages().unwrap().is_empty());
    assert_one(
        &check_secrets(&invented.repository.everything().unwrap()),
        &["CIN-1.4", "a.txt:1"],
    );
}

#[test]
fn cin_1_4_a_secret_that_a_commit_adds_and_another_deletes_is_found() {
    let secret = format!("ghp_{}", "a1B2".repeat(12));
    let patches = format!(
        "commit abc\n+++ b/a\n+one\ncommit def\n+key {secret}\ncommit fed\n-key {secret}\n"
    );
    assert_one(
        &check_secrets_of_history(&patches),
        &["CIN-1.4", "commit def"],
    );
}

#[test]
fn cin_1_4_a_name_that_a_tool_may_read_in_another_way_is_refused() {
    let invented = Invented::new(&[("a.md", ""), ("b-1_2/c.rs", "")]);
    assert!(check_names(&invented.repository.files().unwrap()).is_empty());
    for name in ["a b.md", "a\"b.rs", "\u{e1}.md", "a\tb"] {
        assert_one(&check_names(&[name.to_owned()]), &["CIN-1.4"]);
    }
}

/// Windows has no such name.
#[cfg(unix)]
#[test]
fn cin_1_4_a_file_with_a_strange_name_is_seen() {
    let invented = Invented::new(&[("a\"b.txt", "")]);
    assert_eq!(invented.repository.files().unwrap(), ["a\"b.txt"]);
}

#[test]
fn cin_1_4_a_short_text_in_spanish_is_found_by_its_letters() {
    for text in [
        String::from_iter(["Error: la clave no es v", "\u{e1}", "lida"]),
        String::from_iter(["\u{bf}", "Quieres continuar?"]),
        String::from_iter(["Ma", "\u{f1}", "ana"]),
    ] {
        assert_one(&check_language(&[page(PATH, &text)]), &["CIN-1.4"]);
        assert!(check_language(&[page(PATH, &format!("It says \"{text}\""))]).is_empty());
    }
    let formula = String::from_iter([
        "It took 5 \u{b5}s. The sum of ",
        "\u{3b1}",
        " and 2 \u{d7} 3 \u{2264} 7 \u{2014} yes",
    ]);
    assert!(check_language(&[page(PATH, &formula)]).is_empty());
}
