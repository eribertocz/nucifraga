//! Every error of the file of configuration says the file, the line and what to write (DEL-6.1, CFG-1.5).
//!
//! In the files of these tests, `# here` is at the end of the line that has to be said.

use std::path::Path;

use nucifraga_api::doubles::InventedCertificate;

use crate::answer::{Answer, Faults};
use crate::check::check;
use crate::configuration::{Examined, examine, examine_on};
use crate::storage::shown;
use crate::tests::folder::{Folder, REQUIRED, beginning, with};
use crate::texts::{Catalog, Language, shortened};

const HERE: &str = "# here";

/// Each language, with its word for a line.
const PLACES: [(Language, &str); 2] = [(Language::English, "line"), (Language::Spanish, "línea")];

const NOTHING: [&str; 2] = [
    "Nothing was started or changed.",
    "No se inició ni se cambió nada.",
];

fn line_here(configuration: &str) -> usize {
    let marked: Vec<usize> = (1..)
        .zip(configuration.lines())
        .filter(|(_, line)| line.ends_with(HERE))
        .map(|(number, _)| number)
        .collect();
    assert_eq!(marked.len(), 1, "{configuration}");
    marked[0]
}

/// All that is said of these errors, one line for each one, in both languages.
fn sentences(faults: &Faults) -> [String; 2] {
    PLACES.map(|(language, _)| {
        let answer = Answer::new("check", faults.clone(), Vec::new());
        answer.sentences(&Catalog::of(language).unwrap()).unwrap()
    })
}

/// The only error of a file says what is expected of it, what happened and what to do, and is in the marked line.
fn assert_said(file: &Path, configuration: &str, faults: &Faults, expected: [[&str; 2]; 2]) {
    let line = line_here(configuration);
    let name = shortened(&shown(file));
    let said = sentences(faults);
    for (at, (_, word)) in PLACES.into_iter().enumerate() {
        let [happened, next] = expected[at];
        let nothing = NOTHING[at];
        assert_eq!(
            said[at],
            format!("NUC_DEL_CONFIGURATION {name}, {word} {line}: {happened} {nothing} {next}\n"),
            "{configuration}"
        );
    }
}

/// The same of what `check` finds, also when each line ends as in Windows.
fn assert_each(folder: &Folder, configurations: &[String], expected: [[&str; 2]; 2]) {
    for configuration in configurations {
        for ends in ["\n", "\r\n"] {
            let written = configuration.replace('\n', ends);
            let file = folder.configured(&written);
            assert_said(&file, configuration, &examine(&file).faults, expected);
        }
    }
}

/// The lines in which the errors of a file are.
fn lines(folder: &Folder, configuration: &str) -> Vec<usize> {
    let file = folder.configured(configuration);
    let begins = beginning(&file);
    let [english, _] = sentences(&examine(&file).faults);
    let after = english.lines().map(|said| {
        said.strip_prefix(&begins)
            .unwrap_or_else(|| panic!("{said}"))
    });
    after
        .map(|said| said.split_once(':').unwrap().0.parse().unwrap())
        .collect()
}

/// In each file the only error is in the marked line, whatever its line ends.
fn assert_lines(folder: &Folder, configurations: &[String]) {
    for configuration in configurations {
        for ends in ["\n", "\r\n"] {
            let written = configuration.replace('\n', ends);
            assert_eq!(
                lines(folder, &written),
                [line_here(configuration)],
                "{configuration}"
            );
        }
    }
}

/// What is required, with something in the place of something else.
fn changed(from: &str, to: &str) -> String {
    let changed = REQUIRED.replacen(from, to, 1);
    assert_ne!(changed, REQUIRED);
    changed
}

const ISSUER: &str = "[[identity.issuers]]\n";
const ISSUER_SECRET: &str = "client_secret = { file = \"/etc/nucifraga/oidc.secret\" }";
const STORAGE_KEY: &str = "key = { file = \"/etc/nucifraga/storage.key\" }";
const SECRET: &str = "{ file = \"/etc/nucifraga/oidc.secret\" }";

/// An outside copy in an object store, written in several lines, with this in the place of one of them.
fn object_store(from: &str, to: &str) -> String {
    let store = format!(
        "outside_copy = {{\n  s3 = {{\n    bucket = \"a\",\n    region = \"b\",\n    access_key_id = {SECRET},\n    secret_access_key = {SECRET}\n  }}\n}}"
    );
    let changed = store.replacen(from, to, 1);
    assert_ne!(changed, store);
    with("audit", &changed)
}

#[test]
fn del_6_1_what_is_not_toml_says_its_line() {
    let folder = Folder::new();
    assert_each(
        &folder,
        &[
            with("server", "listen_port 81 # here"),
            changed(ISSUER, "[[identity.issuers]]\nid company # here\n"),
            with("audit", "outside_copy = {\n  path = /mnt # here\n}"),
            changed("[audit]\n", "[audit]\n[storage] # here\n"),
        ],
        [
            [
                "this is not valid TOML.",
                "Correct that line. A key is written name = value, and a text goes between quotes.",
            ],
            [
                "esto no es TOML válido.",
                "Corrija esa línea. Una clave se escribe nombre = valor, y un texto va entre comillas.",
            ],
        ],
    );
}

#[test]
fn del_6_1_an_unknown_key_says_its_line_and_the_nearest_one() {
    let folder = Folder::new();
    assert_each(
        &folder,
        &[changed("[audit]\n", "[audit]\nsigning_kei = 1 # here\n")],
        [
            [
                "the key audit.signing_kei does not exist.",
                "The nearest one is audit.signing_key. Write that name, or remove the line.",
            ],
            [
                "la clave audit.signing_kei no existe.",
                "La más parecida es audit.signing_key. Escriba ese nombre, o quite la línea.",
            ],
        ],
    );
}

/// This version replaced no key, so the old name and the old form are invented: neither has an error of its own.
#[test]
fn del_6_1_an_old_form_gives_the_same_ordinary_error() {
    let folder = Folder::new();
    assert_each(
        &folder,
        &[changed(
            "[server]\n",
            "[server]\nlisten_ports = 47403 # here\n",
        )],
        [
            [
                "the key server.listen_ports does not exist.",
                "The nearest one is server.listen_port. Write that name, or remove the line.",
            ],
            [
                "la clave server.listen_ports no existe.",
                "La más parecida es server.listen_port. Escriba ese nombre, o quite la línea.",
            ],
        ],
    );
    assert_each(
        &folder,
        &[changed(
            "[server]\n",
            "[server]\nlisten_address = 1 # here\n",
        )],
        [
            [
                "the value of server.listen_address is not valid.",
                "It admits this: An IP address of this computer, 0.0.0.0 or ::.",
            ],
            [
                "el valor de server.listen_address no es válido.",
                "Admite esto: Una dirección IP de este equipo, 0.0.0.0 o ::.",
            ],
        ],
    );
}

#[test]
fn del_6_1_a_missing_key_says_the_line_of_its_table_and_what_it_admits() {
    let folder = Folder::new();
    assert_each(
        &folder,
        &[changed(STORAGE_KEY, "key = { } # here")],
        [
            [
                "the key storage.key.file is missing.",
                "Add it. It admits this: The complete path of a file.",
            ],
            [
                "falta la clave storage.key.file.",
                "Agréguela. Admite esto: La ruta completa de un archivo.",
            ],
        ],
    );
}

#[test]
fn del_6_1_a_value_that_is_not_valid_says_its_line_and_what_it_admits() {
    let folder = Folder::new();
    assert_each(
        &folder,
        &[changed(STORAGE_KEY, "key = { file = 5 } # here")],
        [
            [
                "the value of storage.key.file is not valid.",
                "It admits this: The complete path of a file.",
            ],
            [
                "el valor de storage.key.file no es válido.",
                "Admite esto: La ruta completa de un archivo.",
            ],
        ],
    );
}

#[test]
fn del_6_1_a_secret_written_as_a_value_says_its_line_and_its_form() {
    let folder = Folder::new();
    assert_each(
        &folder,
        &[changed(STORAGE_KEY, "key = \"a\" # here")],
        [
            [
                "storage.key holds a secret written in the file.",
                "Put the secret in a file of its own and write here its path: { file = \"path\" }. If others could read this file, change the secret.",
            ],
            [
                "storage.key tiene un secreto escrito en el archivo.",
                "Ponga el secreto en un archivo aparte y escriba aquí su ruta: { file = \"ruta\" }. Si otros pudieron leer este archivo, cambie el secreto.",
            ],
        ],
    );
}

const SECRET_FILE: [[&str; 2]; 2] = [
    [
        "the file of storage.key cannot be read, or does not have the expected form.",
        "Check that it exists, that the account of Nucifraga can read it and that it was not cut.",
    ],
    [
        "el archivo de storage.key no se puede leer, o no tiene la forma esperada.",
        "Compruebe que existe, que la cuenta de Nucifraga puede leerlo y que no está cortado.",
    ],
];

#[test]
fn del_6_1_the_file_of_a_secret_says_its_line_and_what_to_look_at() {
    let folder = Folder::new();
    let none = "key = { file = \"/etc/nucifraga/none\" } # here";
    assert_each(&folder, &[changed(STORAGE_KEY, none)], SECRET_FILE);
}

/// It was there when the configuration was looked at, and not when the storage is going to be taken.
#[test]
fn del_6_1_the_file_of_a_secret_that_goes_away_says_the_same() {
    let folder = Folder::new();
    let configuration = changed(STORAGE_KEY, &format!("{STORAGE_KEY} # here"));
    let file = folder.configured(&configuration);
    let examined = examine(&file);
    std::fs::remove_file(folder.path("storage.key")).unwrap();
    let faults = examined.storage().err().unwrap();
    assert_said(&file, &configuration, &faults, SECRET_FILE);
}

fn on_the_network(folder: &Folder, configuration: &str) -> Examined {
    examine_on(&folder.configured(configuration), |_| true)
}

#[test]
fn del_6_1_a_disk_of_the_network_says_its_line_and_where_to_go() {
    let folder = Folder::new();
    let path = "path = \"/var/lib/nucifraga\"";
    let marked = changed(path, &format!("{path} # here"));
    // The part of a table that is written as a value of several lines.
    let table = format!("[storage]\n{path}\n{STORAGE_KEY}\n");
    let value = format!("storage = {{\n  {path}, # here\n  {STORAGE_KEY}\n}}\n");
    let several = format!("{value}{}", changed(&table, ""));
    for configuration in [marked, several] {
        let faults = on_the_network(&folder, &configuration).faults;
        assert_said(
            &folder.path("nucifraga.toml"),
            &configuration,
            &faults,
            [
                [
                    "the folder of storage.path is on a disk of the network.",
                    "Give a folder on a disk of this computer. A disk of the network does serve for the backups.",
                ],
                [
                    "la carpeta de storage.path está en un disco de red.",
                    "Indique una carpeta en un disco de este equipo. Un disco de red sí sirve para las copias de seguridad.",
                ],
            ],
        );
    }
}

/// The line is that of the first one that is named.
#[test]
fn del_6_1_two_keys_that_do_not_agree_say_a_line_and_the_reason() {
    let folder = Folder::new();
    let first = "[sessions]\nidle = \"2h\" # here\nlongest = \"1h\"\n";
    let last = "[sessions]\nlongest = \"1h\"\nidle = \"2h\" # here\n";
    assert_each(
        &folder,
        &[first, last].map(|sessions| format!("{REQUIRED}{sessions}")),
        [
            [
                "sessions.idle and sessions.longest do not agree.",
                "The time without use cannot be longer than the longest one of a session.",
            ],
            [
                "sessions.idle y sessions.longest no concuerdan.",
                "El tiempo sin uso no puede ser mayor que el máximo de una sesión.",
            ],
        ],
    );
}

#[test]
fn del_6_1_what_is_of_a_later_version_says_its_line_and_what_to_use() {
    let folder = Folder::new();
    let without = REQUIRED.split(ISSUER).next().unwrap();
    let version = env!("CARGO_PKG_VERSION");
    assert_each(
        &folder,
        &[
            format!("{without}[identity]\nmode = \"local\" # here\n"),
            format!("identity = {{\n  mode = \"local\" # here\n}}\n{without}"),
        ],
        [
            [
                &format!("identity.mode does not work yet in this version, {version}."),
                "Use provider, or version 0.11.",
            ],
            [
                &format!("identity.mode todavía no funciona en esta versión, {version}."),
                "Use provider, o la versión 0.11.",
            ],
        ],
    );
}

#[test]
fn cfg_1_5_an_unknown_key_is_in_its_line() {
    let folder = Folder::new();
    assert_lines(
        &folder,
        &[
            "other = 1 # here\n".to_owned() + REQUIRED,
            with("server", "other = 1 # here"),
            with("other", "one = 1 # here"),
            changed(ISSUER, &format!("{ISSUER}other = 1 # here\n")),
            object_store("bucket = \"a\",", "bucket = \"a\",\n    other = 1, # here"),
            // A name that is written between quotes, and one that is cut when it is said.
            with("server", "\"other.one\" = 1 # here"),
            with("server", &format!("{} = 1 # here", "a".repeat(300))),
            // With points, which is not a table of its own.
            "server.other = 1 # here\nserver.address = \"https://a.b\"\n".to_owned()
                + &changed(
                    "[server]\naddress = \"https://nucifraga.example.com\"\n",
                    "",
                ),
        ],
    );
}

#[test]
fn cfg_1_5_a_value_is_in_the_line_of_its_key_or_of_its_part() {
    let folder = Folder::new();
    let scopes = |value: &str| changed(ISSUER, &format!("{ISSUER}scopes = {value}\n"));
    assert_lines(
        &folder,
        &[
            "language = 1 # here\n".to_owned() + REQUIRED,
            with("server", "listen_port = 0 # here"),
            changed("id = \"company\"", "id = 5 # here"),
            object_store("bucket = \"a\",", "bucket = 5, # here"),
            scopes("[\n  \"openid\",\n  5, # here\n  6\n]"),
            // All of it is wrong, and no part. The mark is inside the text.
            scopes("\"\"\" # here\nopenid\"\"\""),
            with(
                "",
                "models = [\n  5 # here\n]\n[limits]\ntokens_per_day = 1000",
            ),
        ],
    );
}

#[test]
fn cfg_1_5_a_secret_is_in_the_line_of_its_key_or_of_its_part() {
    let folder = Folder::new();
    let as_a_value = "access_key_id = \"a\", # here";
    let none = "{ file = \"/etc/nucifraga/none\" }";
    let access = format!("access_key_id = {SECRET},");
    folder.write("other.key", &InventedCertificate::new(2).unwrap().key);
    assert_lines(
        &folder,
        &[
            changed(STORAGE_KEY, "key = 5 # here"),
            changed(ISSUER_SECRET, "client_secret = 5 # here"),
            object_store(&access, as_a_value),
            changed(STORAGE_KEY, &format!("key = {none} # here")),
            changed(ISSUER_SECRET, &format!("client_secret = {none} # here")),
            object_store(&access, &format!("access_key_id = {none}, # here")),
            changed(
                STORAGE_KEY,
                "key = {\n  file = \"/etc/nucifraga/none\" # here\n}",
            ),
            changed(
                STORAGE_KEY,
                "[storage.key]\nfile = \"/etc/nucifraga/none\" # here",
            ),
            with(
                "server",
                "tls_trust_bundle = \"/etc/nucifraga/none\" # here",
            ),
            // Its form is right, and what it holds is not of the certificate.
            with(
                "server",
                "tls_certificate = \"/etc/nucifraga/tls.crt\"\ntls_key = \"/etc/nucifraga/other.key\" # here",
            ),
        ],
    );
}

#[test]
fn cfg_1_5_a_missing_key_is_in_the_header_of_its_table_or_in_the_first_line() {
    let folder = Folder::new();
    let without_storage = changed(
        &format!("[storage]\npath = \"/var/lib/nucifraga\"\n{STORAGE_KEY}\n"),
        "",
    );
    let issuers = REQUIRED.split_once(ISSUER).unwrap();
    assert_lines(
        &folder,
        &[
            changed(
                "[storage]\npath = \"/var/lib/nucifraga\"",
                "[storage] # here",
            ),
            changed(
                &format!("{ISSUER}id = \"company\""),
                "[[identity.issuers]] # here",
            ),
            // Of the second one of a list, its own.
            format!(
                "{REQUIRED}[[identity.issuers]] # here\n{}",
                issuers.1.replace("id = \"company\"\n", "")
            ),
            object_store("s3 = {\n    bucket = \"a\",", "s3 = { # here"),
            format!(
                "identity.issuers = [\n  {{ # here\n    id = \"company\",\n    issuer = \"https://id.example.com\",\n    {ISSUER_SECRET}\n  }}\n]\n{}",
                issuers.0
            ),
            // Its table is there, and the list is not.
            format!("{}[identity] # here\nmode = \"provider\"\n", issuers.0),
            format!("# here\n{}", issuers.0),
        ],
    );
    assert_eq!(lines(&folder, &format!("\n\n{without_storage}")), [1, 1]);
    // What is there with that name is not a table.
    let not_a_table = format!("\n\nstorage = 5\n{without_storage}");
    assert_eq!(lines(&folder, &not_a_table), [1, 1, 3]);
}

/// The header of a table is its own, also after that of another one that is inside it.
#[test]
fn cfg_1_5_the_header_of_a_table_may_come_after_that_of_one_inside_it() {
    let folder = Folder::new();
    let storage = format!("[storage]\npath = \"/var/lib/nucifraga\"\n{STORAGE_KEY}\n");
    let after = "[storage.key]\nfile = \"/etc/nucifraga/storage.key\"\n[storage] # here\n";
    assert_lines(&folder, &[changed(&storage, after)]);
}

/// With points, or with only a table inside it, it has no header of its own.
#[test]
fn cfg_1_5_a_table_without_a_header_is_where_it_is_first_named() {
    let folder = Folder::new();
    let server = "[server]\naddress = \"https://nucifraga.example.com\"\n";
    let storage = format!("[storage]\npath = \"/var/lib/nucifraga\"\n{STORAGE_KEY}\n");
    let points = "server.listen_port = 81 # here\nserver.listen_address = \"127.0.0.1\"\n";
    let inside = "[storage.key] # here\nfile = \"/etc/nucifraga/storage.key\"\n";
    assert_lines(
        &folder,
        &[
            format!("language = \"es\"\n{points}{}", changed(server, "")),
            changed(&storage, inside),
        ],
    );
}

#[test]
fn cfg_1_5_what_does_not_agree_is_in_the_line_of_the_first_one() {
    let folder = Folder::new();
    std::fs::create_dir(folder.path("data")).unwrap();
    folder.write("data/storage.key", &"0f".repeat(32));
    let issuer = REQUIRED.split_once(ISSUER).unwrap().1;
    let repeated = issuer.replace("\"company\"", "\"company\" # here");
    assert_lines(
        &folder,
        &[
            with("server", "listen_address = \"0.0.0.0\" # here"),
            with("server", "tls_key = \"/etc/nucifraga/tls.key\" # here"),
            format!("{REQUIRED}{ISSUER}{repeated}"),
            with(
                "audit",
                "outside_copy = {\n  path = \"/var/lib/nucifraga/inside\" # here\n}",
            ),
            changed(
                STORAGE_KEY,
                "key = {\n  file = \"/var/lib/nucifraga/storage.key\" # here\n}",
            ),
        ],
    );
}

/// What cannot be read is only named.
#[test]
fn cfg_1_5_a_file_that_cannot_be_read_has_no_line() {
    let folder = Folder::new();
    let (answer, _) = check(&folder.path("nothing.toml"));
    let said = answer.sentences(&Catalog::of(Language::English).unwrap());
    let said = said.unwrap();
    assert!(said.contains("nothing.toml cannot be read. "), "{said}");
    assert!(!said.contains(", line "), "{said}");
}
