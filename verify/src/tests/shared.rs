//! Folders made for a test, and what the program says of them.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::Value;

use crate::program::{Answer, answer};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// A folder of its own for each test, deleted when it ends.
pub(super) struct Folder {
    pub(super) path: PathBuf,
}

impl Folder {
    pub(super) fn new() -> Self {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("nucifraga-verify-{}-{number}", std::process::id());
        let path = std::env::temp_dir().join(name);
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    pub(super) fn write(&self, path: &str, content: &[u8]) {
        let path = self.path.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    pub(super) fn read(&self, path: &str) -> Vec<u8> {
        fs::read(self.path.join(path)).unwrap()
    }

    pub(super) fn delete(&self, path: &str) {
        fs::remove_file(self.path.join(path)).unwrap();
    }

    /// Changes one byte, counted from the end, without changing the length.
    pub(super) fn damage(&self, path: &str, from_end: usize) {
        let mut bytes = self.read(path);
        *bytes.iter_mut().rev().take(from_end).last().unwrap() ^= 1;
        self.write(path, &bytes);
    }

    /// Each file with its bytes, by its path.
    pub(super) fn everything(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        gather(&self.path, &mut found);
        found
    }
}

fn gather(folder: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            gather(&path, found);
        } else {
            found.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // A folder of the system for what is temporary: what cannot be deleted now, the system deletes.
        drop(fs::remove_dir_all(&self.path));
    }
}

/// The cases of the model.
pub(super) struct Cases {
    cases: Vec<Value>,
    contents: Vec<Value>,
}

impl Cases {
    pub(super) fn read() -> Self {
        let mut whole: Value =
            serde_json::from_str(include_str!("../../../models/record-cases.json")).unwrap();
        let mut list = |name: &str| whole[name].take().as_array().unwrap().clone();
        Self {
            cases: list("cases"),
            contents: list("contents"),
        }
    }

    pub(super) fn all(&self) -> Vec<Case> {
        self.cases.iter().map(|case| self.made(case)).collect()
    }

    /// The first one with this name.
    pub(super) fn named(name: &str) -> Case {
        let cases = Self::read();
        let case = cases.cases.iter().find(|case| case["name"] == name);
        cases.made(case.unwrap())
    }

    fn made(&self, case: &Value) -> Case {
        let folder = |place: &str| {
            let looked = case["looks_at"].as_array().unwrap().iter();
            let folder = Folder::new();
            for (path, content) in case[place].as_object().unwrap() {
                let at = usize::try_from(content.as_u64().unwrap()).unwrap();
                folder.write(path, self.contents[at].as_str().unwrap().as_bytes());
            }
            (looked.clone().any(|one| one == place), folder)
        };
        let keys = case["keys"].as_array().unwrap().iter();
        Case {
            name: case["name"].as_str().unwrap().to_owned(),
            keys: keys.map(|key| key.as_str().unwrap().to_owned()).collect(),
            storage: folder("storage"),
            outside: folder("outside"),
            found: case["found"].clone(),
        }
    }
}

/// A case in its two folders, each one with whether it is looked at.
pub(super) struct Case {
    pub(super) name: String,
    pub(super) keys: Vec<String>,
    pub(super) storage: (bool, Folder),
    pub(super) outside: (bool, Folder),
    pub(super) found: Value,
}

impl Case {
    pub(super) fn arguments(&self) -> Vec<OsString> {
        let mut arguments: Vec<OsString> = Vec::new();
        for key in &self.keys {
            arguments.extend(["--key".into(), key.into()]);
        }
        for (option, (looked, folder)) in
            [("--storage", &self.storage), ("--outside", &self.outside)]
        {
            if *looked {
                arguments.extend([option.into(), folder.path.clone().into()]);
            }
        }
        arguments
    }

    /// Its report.
    pub(super) fn report(&self) -> Report {
        let mut arguments = self.arguments();
        arguments.push("--json".into());
        Report::of(&answer(&arguments, None).unwrap())
    }
}

/// What a report says, read again.
pub(super) struct Report(pub(super) Value);

impl Report {
    pub(super) fn of(answer: &Answer) -> Self {
        let read: Value = serde_json::from_str(&answer.text).unwrap();
        assert_eq!(read["exit_code"], u64::from(answer.exit));
        Self(read)
    }

    /// Each finding as `<code> <path>: <the beginning of its message>`.
    pub(super) fn findings(&self) -> Vec<(String, String, String)> {
        let text = |one: &Value, name: &str| one[name].as_str().unwrap().to_owned();
        let findings = self.0["findings"].as_array().unwrap().iter();
        findings
            .map(|one| (text(one, "code"), text(one, "about"), text(one, "message")))
            .collect()
    }

    /// The form of each fault of the record, as the model names it, with its path.
    pub(super) fn faults(&self) -> Vec<(&'static str, String)> {
        let findings = self.findings().into_iter();
        findings
            .map(|(code, about, message)| (form(&code, &message), about))
            .collect()
    }

    pub(super) fn notes(&self) -> Vec<String> {
        let notes = self.0["notes"].as_array().unwrap().iter();
        notes
            .map(|note| note.as_str().unwrap().to_owned())
            .collect()
    }

    pub(super) fn exit(&self) -> u64 {
        self.0["exit_code"].as_u64().unwrap()
    }
}

fn form(code: &str, message: &str) -> &'static str {
    match code {
        "NUC_STO_DAMAGED" => "damaged",
        "NUC_DEL_STATE_NEWER" => "newer",
        "NUC_AUD_BROKEN" => {
            let forms = [
                ("The record was altered or is damaged here", "altered"),
                ("A part of the record is missing", "missing"),
                ("The record goes back to seal", "cut"),
                ("Seal ", "key"),
            ];
            let form = forms.iter().find(|(begins, _)| message.starts_with(begins));
            form.unwrap().1
        }
        _ => "other",
    }
}
