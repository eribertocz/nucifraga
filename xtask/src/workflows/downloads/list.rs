//! The list of what is downloaded, with what the rule asks of each one.

use std::collections::BTreeMap;

use serde::Deserialize;
use toml::value::Datetime;

use super::COMPILER;

const SHA_256_LENGTH: usize = 64;
/// What rustup always installs with the profile `minimal`.
const MINIMAL: [&str; 3] = ["cargo", "rust-std", "rustc"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct List {
    download: Vec<Download>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Download {
    name: String,
    version: String,
    /// The word with which a workflow asks for it.
    #[serde(rename = "for")]
    asked_by: String,
    /// From where the value was taken, and how.
    source: String,
    day: Datetime,
    files: BTreeMap<Platform, File>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    address: String,
    sha256: String,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
enum Platform {
    /// The same file in all of them.
    #[serde(rename = "any")]
    Any,
    #[serde(rename = "linux-arm64")]
    LinuxArm64,
    #[serde(rename = "linux-x86-64")]
    LinuxX8664,
    #[serde(rename = "macos-arm64")]
    MacosArm64,
    #[serde(rename = "macos-x86-64")]
    MacosX8664,
    #[serde(rename = "windows-x86-64")]
    WindowsX8664,
}

/// The machines of the workflows, with the platform of each one.
const MACHINES: [(&str, Platform); 5] = [
    ("macos-15", Platform::MacosArm64),
    ("macos-15-intel", Platform::MacosX8664),
    ("ubuntu-24.04", Platform::LinuxX8664),
    ("ubuntu-24.04-arm", Platform::LinuxArm64),
    ("windows-2025", Platform::WindowsX8664),
];

impl Download {
    /// The name of the component, as `rust-toolchain.toml` says it.
    fn component(&self) -> &str {
        self.name.strip_suffix("-preview").unwrap_or(&self.name)
    }

    fn is_for(&self, platform: Platform) -> bool {
        self.files.contains_key(&platform) || self.files.contains_key(&Platform::Any)
    }

    fn lacks(&self) -> Vec<String> {
        let mut reasons = Vec::new();
        for (field, text) in [
            ("name", &self.name),
            ("version", &self.version),
            ("for", &self.asked_by),
            ("source", &self.source),
        ] {
            if text.trim().is_empty() {
                reasons.push(format!("`{}` has an empty `{field}`", self.name));
            }
        }
        if self.day.date.is_none() || self.day.time.is_some() {
            reasons.push(format!("the `day` of `{}` is not a date", self.name));
        }
        if self.files.is_empty() {
            reasons.push(format!("`{}` has no file", self.name));
        }
        for file in self.files.values() {
            let File { address, sha256 } = file;
            if !address.starts_with("https://") || !address.contains(&self.version) {
                reasons.push(format!(
                    "the address `{address}` is not by HTTPS or does not say the version {}",
                    self.version
                ));
            }
            let digits = |one: char| matches!(one, '0'..='9' | 'a'..='f');
            if sha256.len() != SHA_256_LENGTH || !sha256.chars().all(digits) {
                reasons.push(format!("`{sha256}`, of `{address}`, is not a SHA-256"));
            }
        }
        reasons
    }
}

#[derive(Deserialize)]
struct Toolchain {
    toolchain: Compiler,
}

#[derive(Deserialize)]
struct Compiler {
    channel: String,
    #[serde(default)]
    components: Vec<String>,
}

impl List {
    /// It fails, saying the field, if one is missing or is not known.
    pub(super) fn read(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|error| error.to_string())
    }

    /// What each one says badly.
    pub(super) fn lacks(&self) -> Vec<String> {
        self.download.iter().flat_map(Download::lacks).collect()
    }

    /// The compiler is the one that rustup would bring: that version with those components, in every platform.
    pub(super) fn lacks_of_the_compiler(&self, toolchain: &str) -> Vec<String> {
        let Compiler {
            channel,
            components,
        } = match toml::from_str::<Toolchain>(toolchain) {
            Ok(toolchain) => toolchain.toolchain,
            Err(error) => return vec![format!("the compiler is not known: {error}")],
        };
        let wanted = || {
            MINIMAL
                .into_iter()
                .chain(components.iter().map(String::as_str))
        };
        let mut reasons = Vec::new();
        for component in wanted() {
            for (machine, platform) in MACHINES {
                let is_it = |one: &&Download| {
                    one.asked_by == COMPILER
                        && one.component() == component
                        && one.version == channel
                };
                let has = self.download.iter().filter(is_it);
                if has.filter(|one| one.is_for(platform)).count() != 1 {
                    reasons.push(format!(
                        "`{component}` {channel}, of the compiler, is not there once for the machine `{machine}`"
                    ));
                }
            }
        }
        reasons
    }

    /// What a job asks for in one of its machines is there whole.
    pub(super) fn lacks_for(&self, asked: &str, machine: &str) -> Option<String> {
        let Some((_, platform)) = MACHINES.iter().find(|(name, _)| *name == machine) else {
            return Some(format!("of the machine `{machine}` no platform is known"));
        };
        let mut of_it = self
            .download
            .iter()
            .filter(|one| one.asked_by == asked)
            .peekable();
        if of_it.peek().is_none() {
            return Some(format!("`{asked}` is not in the list of downloads"));
        }
        let lacks = of_it.find(|one| !one.is_for(*platform))?;
        Some(format!(
            "`{}`, for `{asked}`, has no file for the machine `{machine}`",
            lacks.name
        ))
    }
}
