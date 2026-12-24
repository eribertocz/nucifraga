//! The files of the repository and its history.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::de::DeserializeOwned;

use crate::problem::Problem;
use crate::process;

/// A file of the repository that is text. Its path is relative to the root, with `/`.
pub(crate) struct Page {
    pub(crate) path: String,
    pub(crate) content: String,
}

impl Page {
    /// Its lines, counted from 1.
    pub(crate) fn lines(&self) -> impl Iterator<Item = (usize, &str)> {
        (1..).zip(self.content.lines())
    }
}

/// A repository, by its root.
#[derive(Clone)]
pub(crate) struct Repository {
    root: PathBuf,
}

impl Repository {
    pub(crate) fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn exists(&self, path: &str) -> bool {
        self.root.join(path).exists()
    }

    /// The text of a file. It fails if it does not exist or is not UTF-8.
    pub(crate) fn read(&self, path: &str) -> Result<String, Problem> {
        fs::read_to_string(self.root.join(path)).map_err(|error| Problem::new(path, error))
    }

    /// A file of TOML in its own type. It fails, naming the file, if it has another shape.
    pub(crate) fn read_toml<T: DeserializeOwned>(&self, path: &str) -> Result<T, Problem> {
        toml::from_str(&self.read(path)?).map_err(|error| Problem::new(path, error))
    }

    /// The text of a file in a commit, or nothing if that commit does not have it.
    pub(crate) fn read_at(&self, commit: &str, path: &str) -> Result<Option<String>, Problem> {
        let place = format!("{commit}:{path}");
        if !process::run(&mut self.git(["cat-file", "-e", &place]))?.success {
            return Ok(None);
        }
        process::read(&mut self.git(["show", &place])).map(Some)
    }

    /// A call to git in this repository.
    pub(crate) fn git<const N: usize>(&self, arguments: [&str; N]) -> Command {
        let mut command = Command::new("git");
        command
            .current_dir(&self.root)
            .args(["-c", "core.quotepath=off"])
            .args(arguments);
        command
    }

    /// Every file that git follows or would follow, in the order of its path.
    pub(crate) fn files(&self) -> Result<Vec<String>, Problem> {
        let list = process::read(&mut self.git([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "--deduplicate",
            "-z",
        ]))?;
        let mut files: Vec<String> = list
            .split_terminator('\0')
            .filter(|path| self.root.join(path).is_file())
            .map(str::to_owned)
            .collect();
        files.sort();
        Ok(files)
    }

    /// Every file, also what is not text: a byte that is not UTF-8 is only a strange letter.
    pub(crate) fn everything(&self) -> Result<Vec<Page>, Problem> {
        let mut pages = Vec::new();
        for path in self.files()? {
            let bytes =
                fs::read(self.root.join(&path)).map_err(|error| Problem::new(&path, error))?;
            let content = String::from_utf8_lossy(&bytes).into_owned();
            pages.push(Page { path, content });
        }
        Ok(pages)
    }

    /// Every file that is text.
    pub(crate) fn pages(&self) -> Result<Vec<Page>, Problem> {
        let mut pages = Vec::new();
        for path in self.files()? {
            let bytes =
                fs::read(self.root.join(&path)).map_err(|error| Problem::new(&path, error))?;
            if let Ok(content) = String::from_utf8(bytes) {
                pages.push(Page { path, content });
            }
        }
        Ok(pages)
    }
}
