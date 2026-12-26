//! The systems for which each version has its files, with the names that C6 gives them (DEL-1.1).

use crate::problem::Problem;

/// The name of the program, which is that of the module.
pub(super) const PROGRAM: &str = "nucifraga";

/// A system with its processor.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Platform {
    /// As C6 names it.
    pub(super) name: &'static str,
    /// As the compiler names it.
    pub(super) target: &'static str,
    pub(super) system: System,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum System {
    /// Its processor, as the images name it. It has an image besides its archive.
    Linux(&'static str),
    Macos,
    Windows,
}

/// In the order of their names, which is that of the sheet.
pub(super) const PLATFORMS: [Platform; 5] = [
    Platform {
        name: "linux-arm64",
        target: "aarch64-unknown-linux-musl",
        system: System::Linux("arm64"),
    },
    Platform {
        name: "linux-x86-64",
        target: "x86_64-unknown-linux-musl",
        system: System::Linux("amd64"),
    },
    Platform {
        name: "macos-arm64",
        target: "aarch64-apple-darwin",
        system: System::Macos,
    },
    Platform {
        name: "macos-x86-64",
        target: "x86_64-apple-darwin",
        system: System::Macos,
    },
    Platform {
        name: "windows-x86-64",
        target: "x86_64-pc-windows-msvc",
        system: System::Windows,
    },
];

impl Platform {
    /// The one of this computer. It fails if C6 does not have it.
    pub(super) fn here() -> Result<&'static Self, Problem> {
        let (system, processor) = (std::env::consts::OS, std::env::consts::ARCH);
        let begins = format!("{processor}-");
        let of_system = |platform: &&Self| match platform.system {
            System::Linux(_) => system == "linux",
            System::Macos => system == "macos",
            System::Windows => system == "windows",
        };
        PLATFORMS
            .iter()
            .filter(of_system)
            .find(|platform| platform.target.starts_with(&begins))
            .ok_or_else(|| {
                Problem::new(format!("{system}, {processor}"), "C6 has no such platform")
            })
    }

    /// The file of the program.
    pub(super) fn program(&self) -> String {
        match self.system {
            System::Windows => format!("{PROGRAM}.exe"),
            System::Linux(_) | System::Macos => PROGRAM.to_owned(),
        }
    }

    pub(super) fn archive(&self, version: &str) -> String {
        match self.system {
            System::Windows => self.file(version, "zip"),
            System::Linux(_) | System::Macos => self.file(version, "tar.gz"),
        }
    }

    pub(super) fn components(&self, version: &str) -> String {
        self.file(version, "cdx.json")
    }

    pub(super) fn image(&self, version: &str) -> String {
        self.file(version, "oci.tar")
    }

    fn file(&self, version: &str, ending: &str) -> String {
        format!("{PROGRAM}-{version}-{}.{ending}", self.name)
    }
}
