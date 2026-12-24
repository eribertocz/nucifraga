//! Invented repositories, for the tests of the checks.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::finding::Finding;
use crate::process;
use crate::repository::{Page, Repository};
use crate::source::Source;

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A folder of its own for each test, deleted when it ends.
pub(crate) struct Invented {
    pub(crate) repository: Repository,
}

impl Invented {
    /// A repository of git with these files and one commit.
    pub(crate) fn new(files: &[(&str, &str)]) -> Self {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("nucifraga-xtask-{}-{number}", std::process::id());
        let root = std::env::temp_dir().join(name);
        fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().map(without_prefix).unwrap();
        let invented = Self {
            repository: Repository::new(root),
        };
        invented.git(&["init", "--quiet", "--initial-branch=main"]);
        for setting in [
            "user.name=Invented",
            "user.email=invented@example.com",
            "commit.gpgsign=false",
            "core.autocrlf=false",
        ] {
            let (key, value) = setting.split_once('=').unwrap();
            invented.git(&["config", key, value]);
        }
        invented.write(files);
        invented.commit("chore: begin");
        invented
    }

    pub(crate) fn write(&self, files: &[(&str, &str)]) {
        for (path, content) in files {
            let path = self.repository.root().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
    }

    /// Commits everything and gives the identifier of the commit.
    pub(crate) fn commit(&self, message: &str) -> String {
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
        self.git(&["rev-parse", "HEAD"]).trim().to_owned()
    }

    pub(crate) fn git(&self, arguments: &[&str]) -> String {
        process::read(self.repository.git([]).args(arguments)).unwrap()
    }
}

impl Drop for Invented {
    fn drop(&mut self) {
        // A folder of the system for what is temporary: what cannot be deleted now, the system deletes.
        drop(fs::remove_dir_all(self.repository.root()));
    }
}

/// Windows writes a whole path with a prefix that git does not read.
fn without_prefix(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\")
        .map_or(path.clone(), PathBuf::from)
}

pub(crate) fn page(path: &str, content: &str) -> Page {
    Page {
        path: path.to_owned(),
        content: content.to_owned(),
    }
}

pub(crate) fn source(path: &str, content: &str) -> Source {
    Source::new(&page(path, content))
}

/// This repository, for the tests that read its own files.
pub(crate) fn this_repository() -> Repository {
    Repository::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap())
}

/// What a person reads of each finding.
pub(crate) fn told(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(Finding::to_string).collect()
}

/// It fails unless there is one finding and it says all these words.
pub(crate) fn assert_one(findings: &[Finding], words: &[&str]) {
    let told = told(findings);
    assert_eq!(told.len(), 1, "{told:#?}");
    for word in words {
        assert!(told[0].contains(word), "{word:?} is not in {told:?}");
    }
}
