use std::collections::{BTreeMap, BTreeSet};

use nucifraga_contracts::Shape;

use super::catalogs::catalog;
use super::folder::{Folder, REQUIRED, complete, faults, with};
use super::specification::{page, quoted, rows, section};
use crate::configuration::{Admits, Form, KEYS, Key, Need, SECRET_FILE};
use crate::texts::{Catalog, Language};
use crate::version::{THIS, Version};

fn named(name: &str) -> &'static Key {
    KEYS.iter().find(|key| key.name == name).unwrap()
}

#[test]
fn cfg_1_2_the_table_of_keys_is_that_of_the_code() {
    let page: &'static str = page("spec/reference/configuration.md").leak();
    let mut left: Vec<&str> = KEYS.iter().map(|key| key.name).collect();
    for row in rows(section(page, "## CFG-2", "## CFG-3")) {
        let names = quoted(row[0]);
        let group = names[0].split('.').next().unwrap();
        let defaults = quoted(row[1]);
        for (at, name) in names.iter().enumerate() {
            let name = name.replace("[]", "").replace(".*", "");
            let name = match name.strip_prefix('.') {
                Some(rest) => format!("{group}.{rest}"),
                None => name,
            };
            let key = named(&name);
            let need = match row[1] {
                "required" => Need::Always,
                "required in `provider`" => Need::InProvider,
                text if text.starts_with("required if there is a model") => Need::WithModels,
                text if text.starts_with('`') => Need::Default(defaults[at]),
                _ => Need::Never,
            };
            assert_eq!(key.need, need, "{name}");
            left.retain(|one| *one != name);
        }
    }
    assert_eq!(left, [""; 0]);
}

#[test]
fn txt_4_1_the_keys_and_their_versions_are_those_of_the_table() {
    let page = page("spec/reference/texts.md");
    let table = section(&page, "| Key of the configuration", "| Argument of");
    let mut versions = BTreeMap::new();
    for row in rows(table).iter().filter(|row| row.len() == 4) {
        versions.insert(quoted(row[0])[0].to_owned(), row[1].to_owned());
    }
    let of_code = KEYS
        .iter()
        .map(|key| (key.name.to_owned(), key.since.to_string()));
    assert_eq!(of_code.collect::<BTreeMap<_, _>>(), versions);
    assert_eq!(KEYS.len(), versions.len());
    assert_eq!(format!("{THIS}.0"), env!("CARGO_PKG_VERSION"));
    assert!(Version(0, 2) < Version(0, 11));
}

/// The words of TXT-4 say the same limits as the code.
#[test]
fn cfg_1_2_what_each_key_admits_is_what_its_words_say() {
    let catalog = Catalog::of(Language::English).unwrap();
    let mut compared = 0;
    for key in KEYS {
        let words = catalog.text(&format!("admitted.{}", key.name)).unwrap();
        let expected = match key.admits {
            Admits::Value(Form::Number(1_000, i64::MAX)) => "A whole number, from 1000".to_owned(),
            Admits::Value(Form::Number(least, most)) => format!("A number from {least} to {most}"),
            Admits::Value(Form::Span(least, most)) => format!("From {least} to {most}"),
            Admits::Value(Form::Truth) => "true or false".to_owned(),
            Admits::Value(Form::Path) => "The complete path of a folder".to_owned(),
            Admits::File(_) => "The complete path of a PEM file".to_owned(),
            _ => continue,
        };
        assert_eq!(words, expected, "{}", key.name);
        compared += 1;
    }
    assert_eq!(compared, 17);
}

#[test]
fn cfg_1_2_a_key_out_of_its_limits_is_refused_by_name() {
    let folder = Folder::new();
    for (table, name, right, wrong) in [
        ("server", "listen_port", "1", "0"),
        ("server", "listen_port", "65535", "65536"),
        ("server", "listen_port", "8443", "\"8443\""),
        ("server", "listen_address", "\"::1\"", "\"localhost\""),
        (
            "server",
            "previous_address",
            "\"https://a.b\"",
            "\"http://a.b\"",
        ),
        ("", "language", "\"en\"", "\"EN\""),
        (
            "",
            "time_zone",
            "\"America/Argentina/Buenos_Aires\"",
            "\"Madrid\"",
        ),
        ("", "time_zone", "\"UTC\"", "\"Europe/\""),
        ("identity", "mode", "\"provider\"", "\"other\""),
        (
            "identity",
            "role_mapping",
            "{ a = \"reader\" }",
            "\"reader\"",
        ),
        (
            "modules",
            "accipiter",
            "{ address = \"https://a.b/c\" }",
            "\"https://a.b\"",
        ),
        (
            "modules",
            "menura_project",
            "\"/srv/semantic\"",
            "\"semantic\"",
        ),
        (
            "network",
            "proxy",
            "\"https://a.b:3128\"",
            "\"http://a.b:3128\"",
        ),
        (
            "telemetry",
            "otlp_endpoint",
            "\"http://[::1]:4318\"",
            "\"a.b:4318\"",
        ),
        ("mcp", "enabled", "true", "\"true\""),
        ("sessions", "idle", "\"5m\"", "\"4m\""),
        ("sessions", "idle", "\"300s\"", "\"299s\""),
        ("sessions", "idle", "\"480m\"", "\"481m\""),
        ("sessions", "longest", "\"24h\"", "\"25h\""),
        ("sessions", "longest", "\"60m\"", "\"59m\""),
        ("retention", "record", "\"90d\"", "\"89d\""),
        ("retention", "record", "\"3650d\"", "\"3651d\""),
        ("retention", "backups", "\"24h\"", "\"1\""),
        (
            "retention",
            "evidence",
            "\"400d\"",
            "\"99999999999999999999d\"",
        ),
        ("retention", "conversations", "\"30d\"", "\"+30d\""),
        (
            "retention",
            "conversations",
            "\"1095d\"",
            "\"18446744073709551615d\"",
        ),
        ("notices", "per_day", "0", "-1"),
        ("notices", "per_day", "10", "11"),
        ("limits", "missions_per_person", "20", "21"),
        ("limits", "missions_per_replica", "500", "0"),
        ("limits", "tokens_per_day", "1000", "999"),
        ("limits", "tokens_per_day", "9223372036854775807", "1e6"),
        (
            "limits",
            "money_per_month",
            "{ currency = \"EUR\", amount = \"0.50\" }",
            "\"200\"",
        ),
        (
            "audit",
            "outside_copy",
            "{ path = \"/mnt/outside/nucifraga\" }",
            "{}",
        ),
        (
            "audit",
            "outside_copy",
            "{ s3 = { bucket = \"a\", region = \"b\", access_key_id = { file = \"/etc/nucifraga/oidc.secret\" }, secret_access_key = { file = \"/etc/nucifraga/oidc.secret\" } } }",
            "{ path = \"/mnt/outside/nucifraga\", s3 = { bucket = \"a\", region = \"b\", access_key_id = { file = \"/etc/nucifraga/oidc.secret\" }, secret_access_key = { file = \"/etc/nucifraga/oidc.secret\" } } }",
        ),
    ] {
        let key = format!("{table}.{name}");
        let key = key.trim_start_matches('.');
        let file = with(table, &format!("{name} = {right}"));
        assert_eq!(faults(&folder, &file), [""; 0], "{key} = {right}");
        let file = with(table, &format!("{name} = {wrong}"));
        let said = faults(&folder, &file);
        assert_eq!(said.len(), 1, "{key} = {wrong}: {said:?}");
        assert!(
            said[0].starts_with(&format!(
                "the value of {key} is not valid. It admits this: "
            )),
            "{said:?}"
        );
    }
}

#[test]
fn cfg_1_1_an_unknown_key_suggests_the_nearest_one() {
    let folder = Folder::new();
    let misspelled = REQUIRED.replace("[storage]\npath", "[storge]\npath");
    let said = faults(&folder, &misspelled);
    assert!(said.contains(
        &"the key storge.path does not exist. The nearest one is storage.path. Correct the name, or remove the line."
            .to_owned()
    ));
    for (table, line, key, near) in [
        (
            "server",
            "adress = \"a\"",
            "server.adress",
            Some("server.address"),
        ),
        ("storage", "s3 = {}", "storage.s3", Some("storage.key")),
        ("", "wholly_different = [1]", "wholly_different", None),
        ("", "\"time.zone\" = 1", "\"time.zone\"", Some("time_zone")),
        (
            "limits",
            "kinds = { answer = { token = 6000 } }",
            "limits.kinds.answer.token",
            Some("limits.kinds.answer.tokens"),
        ),
        (
            "modules",
            "mergus = { address = \"https://a.b\", tokens = 5 }",
            "modules.mergus.tokens",
            Some("modules.mergus.token"),
        ),
        (
            "modules",
            "ceyx = { address = \"https://a.b\", token = { file = \"a\" } }",
            "modules.ceyx.token.file",
            None,
        ),
        (
            "identity.issuers]",
            "id_ = \"a\"",
            "identity.issuers[1].id_",
            Some("identity.issuers[1].id"),
        ),
    ] {
        let near = near.map_or(String::new(), |near| format!("The nearest one is {near}. "));
        assert_eq!(
            faults(&folder, &with(table, line)),
            [format!(
                "the key {key} does not exist. {near}Correct the name, or remove the line."
            )]
        );
    }
}

#[test]
fn cfg_1_2_a_key_that_is_missing_is_named_with_what_it_admits() {
    let folder = Folder::new();
    let missing: Vec<String> = faults(&folder, "")
        .iter()
        .map(|said| said.split(' ').nth(2).unwrap().to_owned())
        .collect();
    let required = [
        "server.address",
        "storage.path",
        "storage.key",
        "audit.signing_key",
        "identity.issuers",
    ];
    assert_eq!(missing, required);
    let said = |file: &str| faults(&folder, file);
    let model = "[[models]]\nname = \"a\"\naddress = \"https://a.b\"\nformat = \"messages\"\noutside = true\n";
    assert_eq!(
        said(&format!("{REQUIRED}{model}")),
        [
            "the key limits.tokens_per_day is missing. Add it. It admits this: A whole number, from 1000."
        ]
    );
    let model = format!("{model}[limits]\ntokens_per_day = 1000\n");
    assert_eq!(said(&format!("{REQUIRED}{model}")), [""; 0]);
    let text = "It admits this: A text that is not empty.";
    let secret = "It admits this: { file = \"path\" }, with the complete path of a file.";
    assert_eq!(
        said(&REQUIRED.replace("id = \"company\"\n", "")),
        [format!(
            "the key identity.issuers[1].id is missing. Add it. {text}"
        )]
    );
    for (here, there, words) in [
        ("change_client_id = \"a\"", "change_client_secret", secret),
        (
            "machine_client_secret = { file = \"/etc/nucifraga/machine.secret\" }",
            "machine_client_id",
            text,
        ),
    ] {
        assert_eq!(
            said(&with("identity.issuers]", here)),
            [format!(
                "the key identity.issuers[1].{there} is missing. Add it. {words}"
            )]
        );
    }
}

#[test]
fn cfg_1_3_with_only_the_required_keys_everything_is_right() {
    let folder = Folder::new();
    let (exit, said) = folder.check(REQUIRED);
    assert_eq!(exit, 0);
    assert_eq!(
        said,
        [
            "audit.signing_key has no effect until version 0.2.",
            "identity.issuers has no effect until version 0.3.",
            "Days are counted in UTC, because time_zone is not given.",
            "It is not connected to any module.",
            "The record will have no copy outside this computer (audit.outside_copy).",
            "The configuration is right. Nothing was started.",
        ]
    );
}

#[test]
fn cfg_3_1_the_complete_file_is_right() {
    let folder = Folder::new();
    assert_eq!(faults(&folder, &complete()), [""; 0]);
    let (_, said) = folder.check(&complete());
    let later = KEYS.iter().filter(|key| key.since > THIS);
    let written = later.filter(|key| {
        let table: toml::Table = complete().parse().unwrap();
        let mut names = key.name.split('.');
        let first = table.get(names.next().unwrap());
        names
            .try_fold(first, |inside, name| Some(inside?.get(name)))
            .flatten()
            .is_some()
    });
    let notes: Vec<String> = written
        .map(|key| format!("{} has no effect until version {}.", key.name, key.since))
        .collect();
    assert!(notes.len() > 10);
    assert_eq!(said[..said.len() - 1], notes);
}

/// The places of state, and what an installer writes: with everything that is optional, and without it.
#[test]
fn cfg_3_1_a_file_with_only_what_an_installer_writes_is_right() {
    let folder = Folder::new();
    let optional = r#"
[modules]
accipiter = { address = "https://accipiter.example.com" }
ceyx = { address = "https://ceyx.example.com" }
mergus = { address = "https://mergus.example.com" }
ornis = { address = "https://ornis.example.com" }
[network]
proxy = "https://proxy.example.com:3128"
[telemetry]
otlp_endpoint = "https://measures.example.com:4318"
"#;
    let server = r#"[server]
listen_address = "0.0.0.0"
listen_port = 8443
tls_certificate = "/etc/nucifraga/tls.crt"
tls_key = "/etc/nucifraga/tls.key"
tls_trust_bundle = "/etc/nucifraga/ca.pem"
previous_address = "https://old.example.com"
"#;
    let audit = "[audit]\nprevious_signing_key = { file = \"/etc/nucifraga/audit.key\" }\n";
    let all = REQUIRED
        .replace("[server]\n", server)
        .replace("[audit]\n", audit);
    assert_eq!(faults(&folder, &format!("{all}{optional}")), [""; 0]);
    assert_eq!(faults(&folder, REQUIRED), [""; 0]);
}

/// A report says the key as the person has to look for it.
#[test]
fn cfg_1_1_an_error_speaks_of_its_key() {
    let folder = Folder::new();
    let (answer, _) = crate::check::check(&folder.configured(&with("server", "listen_port = 0")));
    let json = answer
        .json(&Catalog::of(Language::Spanish).unwrap())
        .unwrap();
    let report = nucifraga_contracts::types::report_1::Report::read(json.as_bytes()).unwrap();
    assert_eq!(
        report.findings.items()[0].about.as_str(),
        "server.listen_port"
    );
}

#[test]
fn cfg_1_2_an_object_store_says_what_it_lacks() {
    let folder = Folder::new();
    let said = faults(&folder, &with("audit", "outside_copy = { s3 = {} }"));
    let text = "A text that is not empty";
    let secret = "{ file = \"path\" }, with the complete path of a file";
    let missing = [
        ("bucket", text),
        ("region", text),
        ("access_key_id", secret),
        ("secret_access_key", secret),
    ]
    .map(|(name, admitted)| {
        format!(
            "the key audit.outside_copy.s3.{name} is missing. Add it. It admits this: {admitted}."
        )
    });
    assert_eq!(said, missing);
}

/// What each key and each part admits, with the key of its text.
fn admitted() -> Vec<(String, Admits)> {
    let keys = KEYS.iter();
    let mut all: Vec<(String, Admits)> = keys
        .map(|key| (format!("admitted.{}", key.name), key.admits))
        .collect();
    let mut next = 0;
    while let Some((_, admits)) = all.get(next).cloned() {
        next = all.len().min(next.saturating_add(1));
        match admits {
            Admits::Each(one) => all.push((one.words.to_owned(), one.admits)),
            Admits::Table(parts) | Admits::OneOf(parts) | Admits::Tables(parts) => {
                let inside = parts.iter().map(|part| part.admitted);
                all.extend(inside.map(|one| (one.words.to_owned(), one.admits)));
            }
            Admits::Secret(_) => {
                let inside = SECRET_FILE.iter().map(|part| part.admitted);
                all.extend(inside.map(|one| (one.words.to_owned(), one.admits)));
            }
            Admits::Value(_) | Admits::File(_) => {}
        }
    }
    all
}

/// Every text that says what is admitted exists, and every one that the catalog has is used.
#[test]
fn txt_4_1_everything_that_is_admitted_has_its_words() {
    let used: BTreeSet<String> = admitted().into_iter().map(|(words, _)| words).collect();
    let texts = catalog(Language::English).into_iter().map(|(key, _)| key);
    let written = texts.filter(|key| key.starts_with("admitted.") || key.starts_with("inside."));
    assert_eq!(used, written.collect());
}

#[test]
fn cfg_3_1_the_closed_lists_are_those_of_the_specification() {
    let lists = admitted()
        .into_iter()
        .filter_map(|(words, admits)| match admits {
            Admits::Value(Form::OneOf(list)) => Some((words, list.to_vec())),
            _ => None,
        });
    let found: BTreeMap<String, Vec<&str>> = lists.collect();
    let catalog = Catalog::of(Language::English).unwrap();
    for words in ["inside.acting", "inside.role", "inside.format"] {
        let said = catalog.text(words).unwrap().replace(" or ", ", ");
        assert_eq!(said.split(", ").collect::<Vec<_>>(), found[words]);
    }
    assert_eq!(found.len(), 5);
    let page = page("spec/reference/configuration.md");
    let roles = section(&page, "Which role each group gives, one name: ", ". ");
    assert_eq!(quoted(roles), found["inside.role"]);
    for (name, words) in [("acting", "inside.acting"), ("format", "inside.format")] {
        let line = page
            .lines()
            .find(|line| line.starts_with(&format!("{name} = ")));
        let (_, list) = line.unwrap().split_once("# ").unwrap();
        assert_eq!(list.split(", ").collect::<Vec<_>>(), found[words]);
    }
}
