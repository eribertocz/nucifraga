//! A folder of a test, with a configuration and its files. It goes away with the test.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use super::specification::{page, section};
use crate::check::check;
use crate::texts::{Catalog, Language};

static NEXT: AtomicU32 = AtomicU32::new(0);

/// What only these tests write in the files of the secrets.
pub(super) const INVENTED: &str = "invented-for-a-test";

pub(super) struct Folder(PathBuf);

impl Folder {
    pub(super) fn new() -> Self {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("nucifraga-{}-{number}", std::process::id());
        let folder = Self(std::env::temp_dir().join(name));
        std::fs::create_dir(&folder.0).unwrap();
        let key = "0f".repeat(32);
        let pem = |kind: &str| {
            let line = |word: &str| format!("-----{word} {kind}-----\n");
            format!("{}AAAA\n{}", line("BEGIN"), line("END"))
        };
        folder.write("storage.key", &format!("{key}\n"));
        folder.write("audit.key", &key);
        folder.write("tls.crt", &pem("CERTIFICATE"));
        folder.write("ca.pem", &pem("CERTIFICATE").repeat(2));
        folder.write("tls.key", &pem("PRIVATE KEY"));
        for secret in [
            "oidc", "change", "prepare", "mandate", "machine", "mergus", "model",
        ] {
            let form = match secret {
                "mergus" => "token",
                "model" => "key",
                _ => "secret",
            };
            folder.write(&format!("{secret}.{form}"), INVENTED);
        }
        folder
    }

    pub(super) fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// Only for its owner, as `ornis` leaves the secrets.
    pub(super) fn write(&self, name: &str, content: &str) {
        let path = self.path(name);
        std::fs::write(&path, content).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::Permissions::from_mode(0o600);
            std::fs::set_permissions(path, mode).unwrap();
        }
    }

    /// A configuration with its places in this folder.
    pub(super) fn configured(&self, configuration: &str) -> PathBuf {
        let here = self.0.to_str().unwrap().replace('\\', "/");
        let places = [
            ("/etc/nucifraga", here.clone()),
            ("/var/lib/nucifraga", format!("{here}/data")),
            ("/mnt/outside/nucifraga", format!("{here}/outside")),
            ("/srv/semantic", format!("{here}/semantic")),
        ];
        let written = places
            .iter()
            .fold(configuration.to_owned(), |text, (from, to)| {
                text.replace(from, to)
            });
        self.write("nucifraga.toml", &written);
        self.path("nucifraga.toml")
    }

    /// What `check` says of a configuration, in sentences and in English, with its code of exit.
    pub(super) fn check(&self, configuration: &str) -> (u8, Vec<String>) {
        said(&self.configured(configuration))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

pub(super) fn said(file: &Path) -> (u8, Vec<String>) {
    let (answer, _) = check(file);
    let catalog = Catalog::of(Language::English).unwrap();
    let said = answer.sentences(&catalog).unwrap();
    (answer.exit(), said.lines().map(str::to_owned).collect())
}

/// The first errors of a configuration, each one without its code nor what did not happen.
pub(super) fn faults(folder: &Folder, configuration: &str) -> Vec<String> {
    let (exit, said) = folder.check(configuration);
    let faults = said
        .iter()
        .filter_map(|line| line.strip_prefix("NUC_DEL_CONFIGURATION "));
    let faults: Vec<String> = faults
        .map(|line| line.replace(" Nothing was started or changed.", ""))
        .collect();
    let end = match faults.len() {
        0 => "The configuration is right. Nothing was started.".to_owned(),
        count => format!("Things to correct: {count}."),
    };
    assert_eq!(exit, if faults.is_empty() { 0 } else { 3 }, "{said:?}");
    assert_eq!(said.last(), Some(&end));
    faults
}

/// The file of CFG-3.
pub(super) fn complete() -> String {
    let page = page("spec/reference/configuration.md");
    section(&page, "```toml\n", "```").to_owned()
}

/// The same with what that file only says in its comments: the object store and the signing key of before.
pub(super) fn with_object_store() -> String {
    let secret = "{ file = \"/etc/nucifraga/oidc.secret\" }";
    let store = format!(
        "outside_copy = {{ s3 = {{ bucket = \"a\", prefix = \"b\", region = \"c\", endpoint = \"https://a.b\", access_key_id = {secret}, secret_access_key = {secret} }} }}\nprevious_signing_key = {{ file = \"/etc/nucifraga/audit.key\" }}"
    );
    let changed = complete().replace(
        "outside_copy = { path = \"/mnt/outside/nucifraga\" }",
        &format!("{store} "),
    );
    assert_ne!(changed, complete());
    changed
}

/// Only what CFG-2 requires.
pub(super) const REQUIRED: &str = r#"
[server]
address = "https://nucifraga.example.com"
[storage]
path = "/var/lib/nucifraga"
key = { file = "/etc/nucifraga/storage.key" }
[audit]
signing_key = { file = "/etc/nucifraga/audit.key" }
[[identity.issuers]]
id = "company"
issuer = "https://id.example.com"
client_id = "nucifraga-read"
client_secret = { file = "/etc/nucifraga/oidc.secret" }
"#;

/// What is required, with one more line inside a table that it has.
pub(super) fn with(table: &str, line: &str) -> String {
    let title = format!("[{table}]\n");
    if REQUIRED.contains(&title) {
        REQUIRED.replacen(&title, &format!("{title}{line}\n"), 1)
    } else if table.is_empty() {
        format!("{line}\n{REQUIRED}")
    } else {
        format!("{REQUIRED}\n{title}{line}\n")
    }
}
