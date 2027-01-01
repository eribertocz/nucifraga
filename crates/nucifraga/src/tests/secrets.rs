use nucifraga_api::doubles::InventedCertificate;
use nucifraga_contracts::Shape;
use nucifraga_contracts::types::report_1::Report;
use toml::Value;

use super::folder::{
    Folder, INVENTED, REQUIRED, beginning, complete, faults, said, with_object_store,
};
use crate::check::check;
use crate::storage::shown;
use crate::texts::{Catalog, Language};

/// What no answer may say.
const SECRET: &str = "s3cr3t-of-a-test";

fn answers(folder: &Folder, configuration: &str) -> String {
    let (answer, _) = check(&folder.configured(configuration));
    let catalogs = [Language::English, Language::Spanish].map(Catalog::of);
    let said = catalogs.map(|catalog| {
        let catalog = catalog.unwrap();
        answer.json(&catalog).unwrap() + &answer.sentences(&catalog).unwrap()
    });
    said.concat()
}

#[test]
fn cfg_1_1_a_secret_written_as_a_value_is_refused_without_showing_it() {
    let folder = Folder::new();
    for value in [format!("\"{SECRET}\""), format!("[\"{SECRET}\"]")] {
        let file = REQUIRED.replace("{ file = \"/etc/nucifraga/storage.key\" }", &value);
        assert_eq!(
            faults(&folder, &file),
            [
                "storage.key holds a secret written in the file. Put the secret in a file of its own and write here its path: { file = \"path\" }. If others could read this file, change the secret."
            ]
        );
        assert!(!answers(&folder, &file).contains(SECRET));
    }
}

/// How many values there are, with those of inside.
fn places(value: &Value) -> usize {
    let inside: usize = match value {
        Value::Table(table) => table.iter().map(|(_, value)| places(value)).sum(),
        Value::Array(items) => items.iter().map(places).sum(),
        _ => 0,
    };
    inside.saturating_add(1)
}

/// Puts another value in one of the places, counted as `places` does.
fn exchange(value: &mut Value, at: &mut usize, other: &Value) {
    if *at == 0 {
        *value = other.clone();
    }
    *at = at.wrapping_sub(1);
    match value {
        _ if *at == usize::MAX => {}
        Value::Table(table) => table
            .iter_mut()
            .for_each(|(_, value)| exchange(value, at, other)),
        Value::Array(items) => items.iter_mut().for_each(|item| exchange(item, at, other)),
        _ => {}
    }
}

/// Whether what is in a place is `{ file = "…" }`.
fn is_secret(value: &Value, at: &mut usize) -> Option<bool> {
    if *at == 0 {
        return Some(value.get("file").is_some());
    }
    *at = at.checked_sub(1)?;
    match value {
        Value::Table(table) => table.iter().find_map(|(_, value)| is_secret(value, at)),
        Value::Array(items) => items.iter().find_map(|item| is_secret(item, at)),
        _ => None,
    }
}

#[test]
fn txt_1_2_no_answer_holds_the_value_of_a_key() {
    let folder = Folder::new();
    let whole = Value::Table(with_object_store().parse().unwrap());
    let text = Value::String(SECRET.to_owned());
    let list = Value::Array(vec![text.clone()]);
    let address = Value::String(format!("https://a:{SECRET}@a.b"));
    let file = Value::Table(toml::toml! { file = "s3cr3t-of-a-test" });
    for other in [text, list, address, file] {
        for place in 1..places(&whole) {
            let mut changed = whole.clone();
            let is_secret = is_secret(&whole, &mut place.clone());
            exchange(&mut changed, &mut place.clone(), &other);
            assert_ne!(changed, whole);
            let changed = changed.as_table().unwrap().to_string();
            let said = answers(&folder, &changed);
            assert!(!said.contains("is not valid TOML"), "{place}");
            assert!(!said.contains(SECRET), "{place}: {said}");
            // No secret written as a value is accepted in silence.
            let refused = said.contains(" holds a secret written in the file.");
            assert_eq!(
                refused,
                is_secret == Some(true) && !other.is_table(),
                "{place}: {said}"
            );
            assert!(!said.contains(INVENTED));
        }
    }
}

#[test]
fn txt_1_2_a_file_that_is_not_toml_is_named_only_by_its_line() {
    let folder = Folder::new();
    let invalid = [
        "this is not valid TOML. Correct that line. A key is written name = value, and a text goes between quotes.",
    ];
    let line = |file: &str| {
        let path = folder.configured(file);
        let (_, said) = said(&path);
        let after = said[0].strip_prefix(&beginning(&path)).unwrap().to_owned();
        after.split_once(':').unwrap().0.parse::<usize>().unwrap()
    };
    for (file, at) in [
        (format!("language = \"es\"\nkey = {SECRET}\n"), 2),
        (format!("a = 1\n\na = \"{SECRET}\"\n"), 3),
        (format!("\"{SECRET}"), 1),
    ] {
        assert_eq!(faults(&folder, &file), invalid, "{file}");
        assert_eq!(line(&file), at, "{file}");
        assert!(!answers(&folder, &file).contains(SECRET));
    }
    std::fs::write(folder.path("bytes.toml"), b"a = 1\nb = \"\xff\"\n").unwrap();
    let (exit, said) = said(&folder.path("bytes.toml"));
    assert_eq!(exit, 3);
    assert!(said[0].contains(", line 2: "), "{said:?}");
    let deep = format!("a{} = 1", ".a".repeat(100_000));
    assert!(!faults(&folder, &deep).is_empty());
    let deep = format!("a = {}", "[".repeat(100_000));
    assert_eq!(faults(&folder, &deep), invalid);
    assert_eq!(line(&deep), 1);
}

#[test]
fn cfg_1_1_a_file_that_cannot_be_read_is_named() {
    let folder = Folder::new();
    for path in [folder.path("nothing.toml"), folder.path("")] {
        let (exit, said) = said(&path);
        assert_eq!(exit, 3);
        let begins = "NUC_DEL_CONFIGURATION The configuration file ";
        assert!(said[0].starts_with(begins) && said[0].contains(" cannot be read. "));
        assert_eq!(said[1], "Things to correct: 1.");
    }
}

#[test]
fn cfg_1_1_the_file_of_each_secret_has_its_form() {
    let folder = Folder::new();
    let complete = complete();
    let key = "0f".repeat(32);
    let certificate = std::fs::read_to_string(folder.path("tls.crt")).unwrap();
    let broken = certificate.replacen("MI", "AA", 1);
    let cut = certificate.split("-----END").next().unwrap().to_owned();
    for (file, key, wrong) in [
        ("storage.key", "storage.key", ""),
        ("storage.key", "storage.key", key.trim_start_matches('0')),
        ("storage.key", "storage.key", &format!("{key}\n\n")),
        ("storage.key", "storage.key", &format!("{key}\n{key}\n")),
        ("storage.key", "storage.key", &"g".repeat(64)),
        ("audit.key", "audit.signing_key", &format!("{key}0")),
        ("tls.crt", "server.tls_certificate", &cut),
        ("tls.key", "server.tls_key", &certificate),
        ("tls.crt", "server.tls_certificate", &broken),
        (
            "tls.key",
            "server.tls_key",
            &InventedCertificate::new(2).unwrap().key,
        ),
        ("ca.pem", "server.tls_trust_bundle", "text"),
        ("oidc.secret", "identity.issuers[1].client_secret", " \n"),
        (
            "machine.secret",
            "identity.issuers[1].machine_client_secret",
            "",
        ),
        ("mergus.token", "modules.mergus.token", ""),
        ("model.key", "models[1].key", ""),
        ("model.key", "models[1].key", &"a".repeat((1 << 20) + 1)),
    ] {
        let right = std::fs::read_to_string(folder.path(file)).unwrap();
        let expected = [format!(
            "the file of {key} cannot be read, or does not have the expected form. Check that it exists, that the account of Nucifraga can read it and that it was not cut."
        )];
        folder.write(file, wrong);
        assert_eq!(faults(&folder, &complete), expected);
        std::fs::remove_file(folder.path(file)).unwrap();
        assert_eq!(faults(&folder, &complete), expected);
        folder.write(file, &right);
    }
    folder.write("storage.key", &format!("{}\r\n", key.to_uppercase()));
    assert_eq!(faults(&folder, &complete), [""; 0]);
}

#[test]
fn cfg_1_1_a_secret_says_only_its_file() {
    let folder = Folder::new();
    let key = |value: &str| REQUIRED.replace("{ file = \"/etc/nucifraga/storage.key\" }", value);
    let admitted = "It admits this: The complete path of a file.";
    assert_eq!(
        faults(&folder, &key("{}")),
        [format!(
            "the key storage.key.file is missing. Add it. {admitted}"
        )]
    );
    for wrong in ["5", "\"\"", "\"storage.key\"", "\"./storage.key\""] {
        assert_eq!(
            faults(&folder, &key(&format!("{{ file = {wrong} }}"))),
            [format!(
                "the value of storage.key.file is not valid. {admitted}"
            )]
        );
    }
    let relative = complete().replace("\"/etc/nucifraga/tls.key\"", "\"tls.key\"");
    assert_eq!(
        faults(&folder, &relative),
        [
            "the value of server.tls_key is not valid. It admits this: The complete path of a PEM file."
        ]
    );
    let more = key("{ file = \"/etc/nucifraga/storage.key\", value = \"a\" }");
    assert_eq!(
        faults(&folder, &more),
        ["the key storage.key.value does not exist. Correct the name, or remove the line."]
    );
}

#[cfg(unix)]
#[test]
fn cfg_1_1_a_note_says_which_secret_others_can_read() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new();
    let files = [
        ("tls.crt", &[][..]),
        ("ca.pem", &[]),
        ("tls.key", &["server.tls_key"]),
        ("storage.key", &["storage.key"]),
        (
            "audit.key",
            &["audit.signing_key", "audit.previous_signing_key"],
        ),
        (
            "oidc.secret",
            &[
                "identity.issuers[1].client_secret",
                "audit.outside_copy.s3.access_key_id",
                "audit.outside_copy.s3.secret_access_key",
            ],
        ),
        (
            "change.secret",
            &["identity.issuers[1].change_client_secret"],
        ),
        (
            "prepare.secret",
            &["identity.issuers[1].prepare_client_secret"],
        ),
        (
            "mandate.secret",
            &["identity.issuers[1].mandate_client_secret"],
        ),
        (
            "machine.secret",
            &["identity.issuers[1].machine_client_secret"],
        ),
        ("mergus.token", &["modules.mergus.token"]),
        ("model.key", &["models[1].key"]),
    ];
    for (file, keys) in files {
        let read_by = |mode: u32| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(folder.path(file), mode).unwrap();
        };
        for others in [0o640, 0o604] {
            read_by(others);
            let (exit, said) = folder.check(&with_object_store());
            assert_eq!(exit, 0, "{said:?}");
            let notes = said.iter().filter_map(|line| {
                let line = line.strip_prefix("Others on this computer can read the file of ")?;
                line.strip_suffix(". Leave it only for the account of Nucifraga.")
            });
            assert_eq!(notes.collect::<Vec<_>>(), keys, "{file}");
        }
        read_by(0o600);
    }
}

/// Whoever opens a pipe waits until somebody writes in it.
#[cfg(unix)]
#[test]
fn cfg_1_1_a_pipe_is_not_waited_for() {
    let folder = Folder::new();
    let pipe = folder.path("pipe");
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.unwrap().success());
    let secret = REQUIRED.replace("/etc/nucifraga/oidc.secret", "/etc/nucifraga/pipe");
    let file = folder.configured(&secret);
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || tell.send((said(&pipe).0, said(&file).0)));
    let limit = std::time::Duration::from_secs(20);
    assert_eq!(told.recv_timeout(limit), Ok((3, 3)));
}

/// What the system says of a file, and where the file is, stay out of the answer. Only the configuration itself is named.
#[test]
fn err_1_4_no_error_holds_a_path_nor_a_text_of_the_system() {
    let folder = Folder::new();
    let place = folder.path("").to_string_lossy().replace('\\', "/");
    let place = place.trim_end_matches('/');
    let configuration = complete().replace("/etc/nucifraga", "/etc/nucifraga/nowhere");
    let said = answers(&folder, &configuration);
    assert!(said.contains("the file of storage.key cannot be read"));
    let invalid = answers(&folder, &format!("{configuration}\n[server]\n"));
    assert!(invalid.contains(": this is not valid TOML."));
    let system = std::fs::read(folder.path("nowhere"))
        .unwrap_err()
        .to_string();
    let configuration = shown(&folder.path("nucifraga.toml"));
    let [said, invalid] = [said, invalid].map(|said| said.replace(&configuration, ""));
    for outside in [place, &system, "duplicate", "nowhere"] {
        assert!(!said.contains(outside), "{outside}: {said}");
        assert!(!invalid.contains(outside), "{outside}: {invalid}");
    }
}

#[test]
fn txt_1_1_the_end_counts_also_the_errors_that_a_report_leaves_out() {
    let folder = Folder::new();
    let many: String = (0..1_200)
        .map(|number| format!("k{number} = 1\n"))
        .collect();
    let (exit, said) = folder.check(&format!("{many}{REQUIRED}"));
    assert_eq!(exit, 3);
    let findings = said.iter().filter(|line| line.starts_with("NUC_"));
    assert_eq!(findings.count(), 1_000);
    assert_eq!(said.last().unwrap(), "Things to correct: 1200.");
}

#[test]
fn ops_1_3_each_error_says_of_what_it_speaks() {
    let folder = Folder::new();
    let about = |configuration: &str| {
        let (answer, _) = check(&folder.configured(configuration));
        let json = answer
            .json(&Catalog::of(Language::English).unwrap())
            .unwrap();
        let report = Report::read(json.as_bytes()).unwrap();
        report.findings.items()[0].about.as_str().to_owned()
    };
    assert_eq!(about("a = 1\n="), "line 2");
    assert_eq!(about(""), "server.address");
    let key = |value: &str| REQUIRED.replace("{ file = \"/etc/nucifraga/storage.key\" }", value);
    assert_eq!(about(&key("5")), "storage.key");
    assert_eq!(about(&key("{ file = 5 }")), "storage.key.file");
    assert_eq!(
        about(&key("{ file = \"/etc/nucifraga/none\" }")),
        "storage.key"
    );
    assert_eq!(about(&format!("other = 1\n{REQUIRED}")), "other");
    let mode = REQUIRED.replace(
        "[[identity.issuers]]",
        "[identity]\nmode = \"local\"\n[[identity.issuers]]",
    );
    assert_eq!(about(&mode), "identity.mode");
    let listen = REQUIRED.replace("[server]", "[server]\nlisten_address = \"::\"");
    assert_eq!(about(&listen), "server.listen_address");
}
