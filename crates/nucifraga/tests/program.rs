//! The program itself, as whoever operates the computer runs it.

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::net::TcpListener;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};
    use std::time::SystemTime;

    const PROGRAM: &str = env!("CARGO_BIN_EXE_nucifraga");

    /// A new folder with a configuration of which every address is that of a door of the test.
    fn configured(port: u16) -> PathBuf {
        let folder =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("check-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("a.key"), "0f".repeat(32)).unwrap();
        let configuration = format!(
            r#"language = "es"
models = [{{ name = "a", address = "{address}", format = "messages", outside = false }}]
[server]
address = "{address}"
[storage]
path = '{path}'
key = {{ file = '{key}' }}
[audit]
signing_key = {{ file = '{key}' }}
outside_copy = {{ s3 = {{ endpoint = "{address}", bucket = "a", region = "a", access_key_id = {{ file = '{key}' }}, secret_access_key = {{ file = '{key}' }} }} }}
[[identity.issuers]]
id = "a"
issuer = "{address}"
client_id = "a"
client_secret = {{ file = '{key}' }}
[modules]
accipiter = {{ address = "{address}" }}
[telemetry]
otlp_endpoint = "{address}"
[limits]
tokens_per_day = 1000
"#,
            address = format_args!("http://localhost:{port}"),
            key = folder.join("a.key").display(),
            path = folder.join("data").display(),
        );
        std::fs::write(folder.join("nucifraga.toml"), configuration).unwrap();
        folder
    }

    fn check(folder: &Path, file: &str) -> Output {
        let mut program = Command::new(PROGRAM);
        program
            .args(["check", "--config", file])
            .current_dir(folder);
        program.output().unwrap()
    }

    /// Each file with its content and when it was last written; and the folder itself.
    fn disk(folder: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
        let written = |path: &Path| path.metadata().unwrap().modified().unwrap();
        let entries = std::fs::read_dir(folder).unwrap();
        let mut disk: BTreeMap<_, _> = entries
            .map(|entry| {
                let path = entry.unwrap().path();
                let content = (std::fs::read(&path).unwrap(), written(&path));
                (path, content)
            })
            .collect();
        disk.insert(folder.to_owned(), (Vec::new(), written(folder)));
        disk
    }

    #[test]
    fn del_2_2_check_opens_no_connection_and_writes_nothing() {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        door.set_nonblocking(true).unwrap();
        let folder = configured(door.local_addr().unwrap().port());
        let before = disk(&folder);
        let right = check(&folder, "nucifraga.toml");
        let wrong = check(&folder, "nothing.toml");
        let after = disk(&folder);
        let knocked = door.accept();
        std::fs::remove_dir_all(&folder).unwrap();

        let said = String::from_utf8(right.stdout).unwrap();
        assert_eq!(right.status.code(), Some(0), "{said}");
        assert!(said.ends_with("La configuración está bien. No se inició nada.\n"));
        assert_eq!(wrong.status.code(), Some(3));
        assert!(right.stderr.is_empty() && wrong.stderr.is_empty());
        assert_eq!(before, after);
        assert_eq!(knocked.unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    }

    #[test]
    fn del_2_3_a_command_that_does_not_exist_ends_with_2() {
        let run = |system: &str| {
            let mut program = Command::new(PROGRAM);
            program.arg("other").env("LC_ALL", system).output().unwrap()
        };
        assert_eq!(run("C").status.code(), Some(2));
        let said = String::from_utf8(run("es_ES.UTF-8").stdout).unwrap();
        assert!(said.contains("La orden other no existe."), "{said}");
    }

    /// Whoever waits for the answer has gone: it was not told, so it did not end well.
    #[cfg(target_os = "linux")]
    #[test]
    fn eng_1_4_an_answer_that_cannot_be_written_is_a_failure() {
        let full = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let mut program = Command::new(PROGRAM);
        let ended = program
            .arg("other")
            .stdout(full)
            .stderr(std::process::Stdio::piped())
            .output()
            .unwrap();
        assert_eq!(ended.status.code(), Some(1));
        let said = String::from_utf8(ended.stderr).unwrap();
        let lines: Vec<&str> = said.lines().collect();
        assert!(lines[0].starts_with("NUC_API_INTERNAL "));
        assert!(
            lines[1].starts_with("system: ") && lines.len() == 2,
            "{said}"
        );
    }

    /// With 256 MiB of memory, a file under its limit whose names would take 30 GB if each one were kept whole.
    #[cfg(target_os = "linux")]
    #[test]
    fn eng_1_14_what_is_kept_of_a_file_does_not_grow_with_its_names() {
        let folder =
            Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("names-{}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        let mut file = format!("[{}]\n", "a".repeat(500_000));
        (0..60_000).for_each(|number| file.push_str(&format!("{number}=1\n")));
        std::fs::write(folder.join("long.toml"), file).unwrap();
        let mut shell = Command::new("sh");
        shell.args([
            "-c",
            "ulimit -v 262144; exec \"$0\" check --config long.toml",
            PROGRAM,
        ]);
        let ended = shell
            .current_dir(&folder)
            .env("LC_ALL", "C")
            .output()
            .unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(ended.status.code(), Some(3), "{ended:?}");
        let said = String::from_utf8(ended.stdout).unwrap();
        // With the five that are required and missing.
        assert!(said.ends_with("Things to correct: 60005.\n"));
    }

    /// Until documents are supported nobody reads them (ARC-1.7).
    #[test]
    fn arc_1_7_no_reader_of_documents_is_among_what_is_delivered() {
        let notices = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../NOTICES");
        let notices = std::fs::read_to_string(notices).unwrap();
        let names = notices.lines().filter_map(|line| line.strip_prefix("- "));
        let names: Vec<&str> = names.filter_map(|name| name.split(' ').next()).collect();
        assert!(names.contains(&"rustls"));
        for reader in [
            "calamine",
            "csv",
            "docx",
            "epub",
            "html5ever",
            "image",
            "lopdf",
            "ooxml",
            "pdf",
            "png",
            "quick-xml",
            "roxmltree",
            "scraper",
            "tar",
            "umya",
            "xml",
            "zip",
        ] {
            let found = names.iter().find(|name| name.starts_with(reader));
            assert_eq!(found, None);
        }
    }
}
