//! An installation made as `ornis` makes it: with what the release sheet says and nothing else (DEL-4.6).

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;
use toml::{Table, Value as Toml};

use super::files::{problem, write};
use super::sheet::at;
use crate::problem::Problem;
use crate::process;

/// How often it is looked at whether the service answers or ended.
const TURN: Duration = Duration::from_millis(50);
/// What a start may last here, where there is nothing to migrate.
const START: Duration = Duration::from_secs(60);

pub(super) struct Installation {
    folder: PathBuf,
    port: u16,
    sheet: Value,
    configuration: PathBuf,
}

/// The service of an installation. It does not outlive whoever started it.
pub(super) struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // It may have ended already.
        self.0.kill().unwrap_or_default();
        self.0.wait().map(drop).unwrap_or_default();
    }
}

impl Installation {
    /// Writes the configuration and the secrets in an empty folder. Every value is invented.
    pub(super) fn new(folder: PathBuf, sheet: Value) -> Result<Self, Problem> {
        let configuration = folder.join("nucifraga.toml");
        // One that nobody has now.
        let place = TcpListener::bind("127.0.0.1:0").and_then(|place| place.local_addr());
        let port = place.map_err(|error| problem(&folder, error))?.port();
        let installation = Self {
            folder,
            port,
            sheet,
            configuration,
        };
        let table = installation.table()?;
        write(&installation.configuration, table.to_string())?;
        Ok(installation)
    }

    /// Where its service listens, in the computer itself.
    pub(super) fn port(&self) -> u16 {
        self.port
    }

    /// Every key that `ornis` writes, and no other.
    fn table(&self) -> Result<Table, Problem> {
        let bindings = at(&self.sheet, "/configuration/bindings");
        let mut table = Table::new();
        let mut set = |key: &Value, value: Toml| put(&mut table, key.as_str(), value);
        let port = self.port;
        set(at(bindings, "/listen_address"), "127.0.0.1".into())?;
        set(at(bindings, "/listen_port"), i64::from(port).into())?;
        set(
            at(bindings, "/public_url"),
            format!("http://localhost:{port}").into(),
        )?;
        set(at(bindings, "/language"), "en".into())?;
        for (number, secret) in list(at(bindings, "/generated_secrets")).iter().enumerate() {
            let bytes = at(secret, "/bytes").as_u64().unwrap_or_default();
            let digit = number.checked_rem(10).unwrap_or_default();
            let content: String = (0..bytes).map(|_| format!("a{digit}")).collect();
            set(
                at(secret, "/key"),
                self.secret(&format!("{number}.key"), &content)?,
            )?;
        }
        for place in list(at(&self.sheet, "/state")) {
            let name = at(place, "/name").as_str().unwrap_or_default();
            set(at(place, "/configuration_key"), self.path(name))?;
        }
        let roles = at(bindings, "/role_mapping");
        let groups = list(at(roles, "/roles")).iter().filter_map(Value::as_str);
        let groups: Table = groups
            .map(|role| (format!("group-{role}"), role.into()))
            .collect();
        set(at(roles, "/key"), groups.into())?;
        let issuer = self.issuer(at(bindings, "/issuer_keys"))?;
        set(at(bindings, "/issuers"), Toml::Array(vec![issuer.into()]))?;
        Ok(table)
    }

    fn issuer(&self, keys: &Value) -> Result<Table, Problem> {
        let mut issuer = Table::new();
        issuer.insert("id".to_owned(), "company".into());
        issuer.insert("issuer".to_owned(), "https://id.example.com".into());
        for (key, value) in [
            ("client_id", "invented".into()),
            ("client_secret", self.secret("client", "invented")?),
            ("groups_claim", "groups".into()),
            ("scope_ceiling", vec!["openid"].into()),
        ] {
            put(&mut issuer, keys.get(key).and_then(Value::as_str), value)?;
        }
        Ok(issuer)
    }

    /// A file that only its owner reads, as `ornis` leaves it, and how the configuration names it.
    fn secret(&self, name: &str, content: &str) -> Result<Toml, Problem> {
        let path = self.folder.join(name);
        write(&path, content)?;
        #[cfg(unix)]
        process::read(Command::new("chmod").arg("600").arg(&path))?;
        let file = Table::from_iter([("file".to_owned(), self.path(name))]);
        Ok(file.into())
    }

    fn path(&self, name: &str) -> Toml {
        self.folder.join(name).display().to_string().into()
    }

    /// A call to a command of the sheet. `place` is the folder of the backup, in the commands that have one.
    fn command(&self, program: &Path, name: &str, place: &Path) -> Command {
        let mut command = Command::new(program);
        command.current_dir(&self.folder).env("LC_ALL", "C");
        for word in list(at(&self.sheet, &format!("/commands/{name}"))) {
            match word.as_str().unwrap_or_default() {
                "{configuration}" => command.arg(&self.configuration),
                "{destination}" | "{source}" => command.arg(place),
                word => command.arg(word),
            };
        }
        command
    }

    /// Runs a command that has to end well, and gives what it said.
    pub(super) fn run(&self, program: &Path, name: &str) -> Result<String, Problem> {
        self.run_with(program, name, Path::new(""))
    }

    pub(super) fn run_with(
        &self,
        program: &Path,
        name: &str,
        place: &Path,
    ) -> Result<String, Problem> {
        let ended = process::run(&mut self.command(program, name, place))?;
        if ended.success {
            return Ok(ended.output);
        }
        Err(Problem::new(name, ended.everything().trim()))
    }

    /// Starts the service and waits until it is ready.
    pub(super) fn start(&self, program: &Path) -> Result<Running, Problem> {
        let log = fs::File::create(self.folder.join("log"));
        let log = log.map_err(|error| problem(&self.folder, error))?;
        let mut command = self.command(program, "start", Path::new(""));
        command.stdout(log).stderr(Stdio::inherit());
        // Alone in its group, so that what is said to it is said to nobody else.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x200);
        let child = command.spawn().map_err(|error| problem(program, error))?;
        let mut running = Running(child);
        let since = Instant::now();
        while self.run(program, "probe").is_err() {
            if self.ended(&mut running)?.is_some() || since.elapsed() > START {
                let said = fs::read_to_string(self.folder.join("log")).unwrap_or_default();
                return Err(Problem::new("start", format!("it is not ready\n{said}")));
            }
            std::thread::sleep(TURN);
        }
        Ok(running)
    }

    /// Asks the service to stop and looks at whether it does it in order and in its time.
    pub(super) fn stop(&self, mut running: Running) -> Result<(), Problem> {
        process::read(&mut stop_signal(running.0.id()))?;
        let since = Instant::now();
        let promised = at(&self.sheet, "/stop_seconds")
            .as_u64()
            .unwrap_or_default();
        while since.elapsed() <= Duration::from_secs(promised) {
            if let Some(code) = self.ended(&mut running)? {
                return (code == Some(0))
                    .then_some(())
                    .ok_or_else(|| Problem::new("stop", format!("it ended with {code:?}")));
            }
            std::thread::sleep(TURN);
        }
        Err(Problem::new("stop", "it did not end in its time"))
    }

    /// The code of exit of the service, if it ended.
    fn ended(&self, running: &mut Running) -> Result<Option<Option<i32>>, Problem> {
        let ended = running.0.try_wait();
        let ended = ended.map_err(|error| problem(&self.folder, error))?;
        Ok(ended.map(|status| status.code()))
    }
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Writes a value under a key with points, with the tables that it needs. A key that the sheet does not have is a
/// mistake of the sheet.
fn put(table: &mut Table, key: Option<&str>, value: Toml) -> Result<(), Problem> {
    let key =
        key.ok_or_else(|| Problem::new("the sheet", "it does not name a key that it has to"))?;
    let Some((outer, inner)) = key.split_once('.') else {
        table.insert(key.to_owned(), value);
        return Ok(());
    };
    let next = table
        .entry(outer)
        .or_insert_with(|| Table::new().into())
        .as_table_mut()
        .ok_or_else(|| Problem::new(key, "it is inside a key that is no table"))?;
    put(next, Some(inner), value)
}

#[cfg(unix)]
fn stop_signal(process: u32) -> Command {
    let mut kill = Command::new("kill");
    kill.args(["-s", "TERM", &process.to_string()]);
    kill
}

/// Windows has no signals: it is `Ctrl+Break`, said to the group of the process by whoever shares its console.
#[cfg(windows)]
fn stop_signal(process: u32) -> Command {
    let call = format!(
        "$call = Add-Type -PassThru -Name Console -MemberDefinition '[DllImport(\"kernel32.dll\")] public static extern bool GenerateConsoleCtrlEvent(uint kind, uint group);'; if (-not $call::GenerateConsoleCtrlEvent(1, {process})) {{ exit 1 }}"
    );
    let mut shell = Command::new("powershell");
    shell.args(["-NoProfile", "-NonInteractive", "-Command", &call]);
    shell
}
