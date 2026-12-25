//! A service of a test: its folder, its process and what it says.

use std::cell::Cell;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use nucifraga_contracts::types::error_1::Error;
use nucifraga_contracts::{Json, Object, Shape};

pub(super) const PROGRAM: &str = env!("CARGO_BIN_EXE_nucifraga");

/// What only these tests write in the files of the keys and of the secret.
const KEYS: [&str; 2] = [
    "0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f0f",
    "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1",
];
const SECRET: &str = "invented-for-a-test";

/// What any wait of these tests may last. None of them needs it: whoever passes it hangs, and the test says at what.
const PATIENCE: Duration = Duration::from_secs(60);

/// Looks again and again, until it is so.
pub(super) fn wait_until(what: &str, mut is_so: impl FnMut() -> bool) {
    let since = Instant::now();
    while !is_so() {
        assert!(since.elapsed() < PATIENCE, "still waiting until {what}");
    }
}

/// The code with which a process ends. Nothing, if a signal ended it.
pub(super) fn exit(process: &mut Child) -> Option<i32> {
    let mut ended = None;
    wait_until("the process ends", || {
        std::thread::sleep(Duration::from_millis(1));
        ended = process.try_wait().unwrap();
        ended.is_some()
    });
    ended.unwrap().code()
}

/// What a program that ends by itself says.
pub(super) fn output(mut program: Command) -> Output {
    let (ends, ended) = channel();
    std::thread::spawn(move || ends.send(program.output().unwrap()));
    ended.recv_timeout(PATIENCE).expect("the program ends")
}

static NEXT: AtomicU32 = AtomicU32::new(0);

/// A folder with a configuration, its keys and, once it starts, its storage. It goes away with the test.
pub(super) struct Folder {
    pub(super) path: PathBuf,
    port: Cell<u16>,
    server: String,
}

impl Folder {
    pub(super) fn new() -> Self {
        Self::with("http://localhost:1", "")
    }

    /// With this address and these lines more for the server.
    pub(super) fn with(address: &str, lines: &str) -> Self {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("service-{}-{number}", std::process::id());
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir(&path).unwrap();
        for (file, content) in [("a.key", KEYS[0]), ("b.key", KEYS[1]), ("a.secret", SECRET)] {
            std::fs::write(path.join(file), content).unwrap();
        }
        let server = format!("address = \"{address}\"\n{lines}\n");
        let folder = Self {
            path,
            port: Cell::new(0),
            server,
        };
        folder.move_elsewhere();
        folder
    }

    /// Changes to a port that is free now.
    pub(super) fn move_elsewhere(&self) {
        let _place = self.take_port();
    }

    pub(super) fn port(&self) -> u16 {
        self.port.get()
    }

    /// Changes to a port that nobody has, which is busy while its listener lives.
    pub(super) fn take_port(&self) -> TcpListener {
        let place = TcpListener::bind("127.0.0.1:0").unwrap();
        self.port.set(place.local_addr().unwrap().port());
        self.configure("a.key");
        place
    }

    /// Writes the configuration, with this file as the key of the storage.
    pub(super) fn configure(&self, key: &str) {
        let file = |name: &str| format!("'{}'", self.path.join(name).display());
        let configuration = format!(
            "[server]\n{}listen_port = {}\n[storage]\npath = {}\nkey = {{ file = {} }}\n[audit]\nsigning_key = {{ file = {} }}\n[[identity.issuers]]\nid = \"a\"\nissuer = \"https://id.example.com\"\nclient_id = \"a\"\nclient_secret = {{ file = {} }}\n",
            self.server
                .replace("{folder}", &self.path.display().to_string()),
            self.port(),
            file("data"),
            file(key),
            file("b.key"),
            file("a.secret"),
        );
        std::fs::write(self.path.join("nucifraga.toml"), configuration).unwrap();
    }

    pub(super) fn data(&self) -> PathBuf {
        self.path.join("data")
    }

    pub(super) fn command(&self, name: &str) -> Command {
        let mut program = Command::new(PROGRAM);
        program
            .args([name, "--config", "nucifraga.toml"])
            .current_dir(&self.path)
            .env("LC_ALL", "C")
            .env("HOME", self.path.join("home"))
            .env("TMPDIR", self.path.join("temporary"));
        program
    }

    /// Starts it, and does not wait for it.
    pub(super) fn begin(&self) -> Service<'_> {
        self.begin_as(self.command("serve"))
    }

    /// The same, with an order that ends in it.
    pub(super) fn begin_as(&self, mut program: Command) -> Service<'_> {
        program.stdout(Stdio::piped()).stderr(Stdio::piped());
        // Alone in its group, so that what is said to it is not said to the test.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut program, 0x200);
        let mut process = program.spawn().unwrap();
        let read = BufReader::new(process.stdout.take().unwrap()).lines();
        let (hears, said) = channel();
        std::thread::spawn(move || {
            for line in read.map_while(Result::ok) {
                // The test may have ended before.
                hears.send(line).unwrap_or_default();
            }
        });
        Service {
            folder: self,
            process,
            said,
        }
    }

    /// Starts it and waits until it says that it is ready.
    pub(super) fn start(&self) -> Service<'_> {
        self.start_and_hear().0
    }

    /// The same, with what it said. If somebody took its port meanwhile, nothing began, and it takes another one.
    pub(super) fn start_and_hear(&self) -> (Service<'_>, Vec<Line>) {
        loop {
            let mut service = self.begin();
            let lines = service.until_ready();
            let last = lines.last().unwrap();
            if last.code() != Some("NUC_DEL_LISTEN") {
                assert!(last.message().contains(" is ready at "), "{last:?}");
                return (service, lines);
            }
            self.move_elsewhere();
        }
    }

    /// One that does not start, whole: its code of exit and its lines.
    pub(super) fn refused(&self) -> (i32, Vec<Line>) {
        let ended = output(self.command("serve"));
        assert!(ended.stderr.is_empty(), "{ended:?}");
        let said = String::from_utf8(ended.stdout).unwrap();
        let lines = said.lines().map(|line| Line::read(line, self)).collect();
        (ended.status.code().unwrap(), lines)
    }

    pub(super) fn probe(&self) -> Output {
        output(self.command("probe"))
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.path).unwrap();
    }
}

/// A process that serves. It is killed with the test.
pub(super) struct Service<'a> {
    pub(super) folder: &'a Folder,
    pub(super) process: Child,
    said: Receiver<String>,
}

impl Service<'_> {
    /// The next line of its log. Nothing, once it ends.
    pub(super) fn line(&mut self) -> Option<Line> {
        match self.said.recv_timeout(PATIENCE) {
            Ok(line) => Some(Line::read(&line, self.folder)),
            Err(RecvTimeoutError::Disconnected) => None,
            Err(RecvTimeoutError::Timeout) => panic!("it says nothing else, and does not end"),
        }
    }

    /// Its lines until it says that it is ready, or until it ends.
    pub(super) fn until_ready(&mut self) -> Vec<Line> {
        let mut lines = Vec::new();
        while let Some(line) = self.line() {
            let is_ready = line.message().contains(" is ready at ");
            lines.push(line);
            if is_ready {
                break;
            }
        }
        lines
    }

    /// Asks it to stop, as each system does.
    pub(super) fn stop(&self) {
        signal(&self.process, "TERM");
    }

    /// Waits for its end, and gives its code of exit and what was left of its log.
    pub(super) fn end(&mut self) -> (Option<i32>, Vec<Line>) {
        let lines = std::iter::from_fn(|| self.line()).collect();
        let mut failures = String::new();
        let errors = self.process.stderr.as_mut().unwrap();
        errors.read_to_string(&mut failures).unwrap();
        assert_eq!(failures, "");
        (exit(&mut self.process), lines)
    }

    /// Stops it, and looks at whether it did it in order.
    pub(super) fn stop_in_order(mut self) {
        self.stop();
        let (exit, lines) = self.end();
        assert_eq!(exit, Some(0), "{lines:?}");
        let last = lines.last().unwrap();
        assert_eq!(last.message(), "Nucifraga stopped in order.");
    }

    pub(super) fn connect(&self) -> std::io::Result<TcpStream> {
        let stream = TcpStream::connect(("127.0.0.1", self.folder.port()))?;
        // While nobody listens there, the system may join a connection with itself.
        if stream.local_addr()? == stream.peer_addr()? {
            return Err(ErrorKind::ConnectionRefused.into());
        }
        stream.set_read_timeout(Some(PATIENCE))?;
        Ok(stream)
    }

    /// What it answers to a request that closes its connection.
    pub(super) fn ask(&self, request: &str) -> Answer {
        let mut stream = self.connect().unwrap();
        let request = format!("{request}\r\nHost: a\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).unwrap();
        Answer::read(stream, self.folder)
    }
}

impl Drop for Service<'_> {
    fn drop(&mut self) {
        // It may have ended already.
        self.process.kill().unwrap_or_default();
        self.process.wait().unwrap();
    }
}

#[cfg(unix)]
pub(super) fn signal(process: &Child, name: &str) {
    let mut kill = Command::new("kill");
    kill.args(["-s", name, &process.id().to_string()]);
    assert!(kill.status().unwrap().success());
}

/// Windows has no signals: it is `Ctrl+Break`, said to the group of the process by whoever shares its console.
#[cfg(windows)]
pub(super) fn signal(process: &Child, _: &str) {
    let call = format!(
        "$call = Add-Type -PassThru -Name Console -MemberDefinition '[DllImport(\"kernel32.dll\")] public static extern bool GenerateConsoleCtrlEvent(uint kind, uint group);'; if (-not $call::GenerateConsoleCtrlEvent(1, {})) {{ exit 1 }}",
        process.id()
    );
    let mut shell = Command::new("powershell");
    shell.args(["-NoProfile", "-NonInteractive", "-Command", &call]);
    assert!(shell.status().unwrap().success());
}

/// A line of the log, which always has the form of OPS-2.3 and holds nothing that it should not.
#[derive(Debug)]
pub(super) struct Line(Vec<(String, String)>);

impl Line {
    fn read(line: &str, folder: &Folder) -> Self {
        let Ok(Json::Object(line)) = Open::read(line.as_bytes()).map(|line| line.0) else {
            panic!("it is not an object: {line}");
        };
        let members = line.members().map(|(name, value)| match value {
            Json::Text(text) => (name.to_owned(), text.clone()),
            _ => panic!("{name} is not a text"),
        });
        let line = Self(members.collect());
        let known = [
            "code",
            "level",
            "message",
            "replica",
            "request_id",
            "timestamp",
            "trace_id",
        ];
        let names: Vec<&str> = line.0.iter().map(|(name, _)| name.as_str()).collect();
        assert!(names.iter().all(|name| known.contains(name)), "{line:?}");
        for always in ["level", "message", "replica", "timestamp"] {
            assert!(names.contains(&always), "{line:?}");
        }
        let words = ["info", "warn", "error"];
        assert!(words.contains(&line.get("level").unwrap()), "{line:?}");
        // Of the configuration only the address, the port and the place of the storage are said (TXT-1.2).
        let data = folder.data().display().to_string();
        folder.has_nothing_of_it(&line.message().replace(&data, ""));
        line
    }

    pub(super) fn get(&self, name: &str) -> Option<&str> {
        let mut members = self.0.iter();
        let found = members.find(|(one, _)| one == name);
        found.map(|(_, value)| value.as_str())
    }

    pub(super) fn message(&self) -> &str {
        self.get("message").unwrap()
    }

    pub(super) fn code(&self) -> Option<&str> {
        self.get("code")
    }
}

/// Any object.
struct Open(Json);

impl Shape for Open {
    fn from_json(json: Json) -> Result<Self, nucifraga_contracts::Refusal> {
        Ok(Self(json))
    }

    fn to_json(&self) -> Json {
        Json::Object(Object::default())
    }
}

impl Folder {
    fn has_nothing_of_it(&self, said: &str) {
        let folder = self.path.display().to_string();
        for value in [folder.as_str(), SECRET, KEYS[0], KEYS[1], "id.example.com"] {
            assert!(!said.contains(value), "{said}");
        }
    }
}

/// An answer of HTTP, which never holds a path or a value of the configuration (ERR-1.4, TXT-1.2).
pub(super) struct Answer {
    pub(super) state: String,
    heads: Vec<(String, String)>,
    body: String,
}

impl Answer {
    pub(super) fn read(mut stream: impl Read, folder: &Folder) -> Self {
        let mut said = String::new();
        stream.read_to_string(&mut said).unwrap();
        let (head, body) = said.split_once("\r\n\r\n").unwrap();
        let mut lines = head.split("\r\n");
        let state = lines.next().unwrap().split(' ').nth(1).unwrap();
        let heads = lines.map(|line| line.split_once(": ").unwrap());
        let answer = Self {
            state: state.to_owned(),
            heads: heads
                .map(|(name, value)| (name.to_owned(), value.to_owned()))
                .collect(),
            body: body.to_owned(),
        };
        // The digits of its number may say anything.
        let known = said.replace(answer.head("x-request-id").unwrap(), "");
        folder.has_nothing_of_it(&known);
        for value in ["localhost", "127.0.0.1", &folder.port().to_string()] {
            assert!(!known.contains(value), "{known}");
        }
        answer
    }

    pub(super) fn head(&self, name: &str) -> Option<&str> {
        let mut heads = self.heads.iter();
        let found = heads.find(|(one, _)| one == name);
        found.map(|(_, value)| value.as_str())
    }

    pub(super) fn error(&self) -> Error {
        Error::read(self.body.as_bytes()).unwrap()
    }
}
