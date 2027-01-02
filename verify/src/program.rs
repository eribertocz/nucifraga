//! What the program answers to what was written.

use std::ffi::OsString;

use serde_json::{Value, json};

use crate::arguments::{FORM, Manner, Misuse, Order, PROGRAM};
use crate::fault::{Fault, Form, Note, Said};
use crate::installation::Stop;
use crate::schema::Schemas;
use crate::verification::verify;
use crate::words::{Language, Words, inside};

/// How many findings, and how many notes, a report admits (TXT-1.1).
const MOST: usize = 1000;

/// The case of `NUC_STO_UNAVAILABLE` that is said.
const REFUSED: &str = ".verifying";

/// What is written on the screen, and the code of exit (OPS-1.1).
pub(crate) struct Answer {
    pub(crate) exit: u8,
    pub(crate) text: String,
}

/// An error, with the texts of its case and what fills them.
struct Finding {
    code: &'static str,
    case: &'static str,
    about: String,
    values: Vec<(&'static str, String)>,
}

/// What is answered, before it has a language.
struct Report {
    exit: u8,
    findings: Vec<Finding>,
    notes: Vec<Note>,
}

/// `system` is the language of the operating system, as it says it. It fails only if the program was built with a schema or
/// a catalog that cannot be read.
pub(crate) fn answer(
    arguments: &[OsString],
    system: Option<&str>,
) -> Result<Answer, serde_json::Error> {
    let manner = Manner::read(arguments);
    let language = manner
        .language
        .unwrap_or_else(|| Language::of_system(system));
    let words = Words::read(language)?;
    let report = match Order::read(arguments) {
        Ok(order) => Report::of(verify(&order, &Schemas::read()?)),
        Err(misuse) => Report::of_misuse(misuse, &words),
    };
    let text = if manner.json {
        report.document(&words).to_string()
    } else {
        report.sentences(&words)
    };
    Ok(Answer {
        exit: report.exit,
        text,
    })
}

impl Report {
    fn of(verified: Result<crate::verification::Outcome, Stop>) -> Self {
        let (exit, findings, notes) = match verified {
            Ok(outcome) => {
                let exit = if outcome.faults.is_empty() { 0 } else { 5 };
                let findings = outcome.faults.into_iter().map(Finding::of_record);
                (exit, findings.collect(), outcome.notes)
            }
            Err(Stop::Damaged(path)) => Self::of_file(path, ".item"),
            Err(Stop::Another(path)) => Self::of_file(path, ".of-another-installation"),
            Err(Stop::Refused(path)) => {
                let path = inside(&path);
                let refused = Finding {
                    code: "NUC_STO_UNAVAILABLE",
                    case: REFUSED,
                    about: path.clone(),
                    values: vec![("path", path)],
                };
                (4, vec![refused], Vec::new())
            }
            Err(Stop::Newer) => {
                let newer = Finding {
                    code: "NUC_DEL_STATE_NEWER",
                    case: "",
                    about: String::new(),
                    values: Vec::new(),
                };
                (4, vec![newer], Vec::new())
            }
        };
        Self {
            exit,
            findings,
            notes,
        }
    }

    /// What a file that says what a folder is has wrong, which counts as one.
    fn of_file(path: &str, case: &'static str) -> (u8, Vec<Finding>, Vec<Note>) {
        let damaged = Finding {
            code: "NUC_STO_DAMAGED",
            case,
            about: path.to_owned(),
            values: vec![("path", path.to_owned())],
        };
        let failed = Note::new(Said::Failed, &[("count", "1".to_owned())]);
        (5, vec![damaged], vec![failed])
    }

    fn of_misuse(misuse: Misuse, words: &Words) -> Self {
        let (case, about, values) = match misuse {
            Misuse::Folders => (".folders", String::new(), Vec::new()),
            Misuse::Form => {
                let values = vec![("command", PROGRAM.to_owned()), ("form", FORM.to_owned())];
                (".form", String::new(), values)
            }
            Misuse::Value(argument, value) => {
                let admitted = words.say(&format!("argument.{argument}"), &[]);
                let values = vec![("path", value.clone()), ("admitted", admitted)];
                (".file", value, values)
            }
        };
        let finding = Finding {
            code: "NUC_DEL_COMMAND",
            case,
            about,
            values,
        };
        Self {
            exit: 2,
            findings: vec![finding],
            notes: Vec::new(),
        }
    }

    /// Each note in the language, no more than a report admits.
    fn notes(&self, words: &Words) -> Vec<String> {
        let all = self.notes.iter();
        let mut notes: Vec<String> = all
            .map(|note| words.say(note.said.key(), &note.values))
            .collect();
        if notes.len() > MOST {
            let kept = MOST.saturating_sub(1);
            let more = notes.len().saturating_sub(kept).to_string();
            notes.truncate(kept);
            notes.push(words.say("notes.more", &[("count", more)]));
        }
        notes
    }

    /// `nucifraga.report` (OPS-1.3).
    fn document(&self, words: &Words) -> Value {
        let findings = self.findings.iter().take(MOST);
        let findings: Vec<Value> = findings.map(|finding| finding.document(words)).collect();
        json!({
            "contract": "nucifraga.report",
            "contract_version": "1.0.0",
            "command": PROGRAM,
            "version": env!("CARGO_PKG_VERSION"),
            "exit_code": self.exit,
            "findings": findings,
            "notes": self.notes(words),
        })
    }

    /// The same, one sentence in each line.
    fn sentences(&self, words: &Words) -> String {
        let findings = self.findings.iter().take(MOST);
        let findings = findings.map(|finding| {
            let (happened, next) = finding.said(words);
            format!("{} {happened} {next}", finding.code)
        });
        let lines: Vec<String> = findings.chain(self.notes(words)).collect();
        lines.join("\n")
    }
}

impl Finding {
    fn of_record(fault: Fault) -> Self {
        let path = inside(&fault.path);
        let (case, values) = match fault.form {
            Form::Altered => (".altered", vec![("path", path.clone())]),
            Form::Missing => (".missing", vec![("path", path.clone())]),
            Form::Cut { number, outside } => {
                let seals = vec![
                    ("number", number.to_string()),
                    ("outside", outside.to_string()),
                ];
                (".cut", seals)
            }
            Form::Key { number, kid } => {
                (".key", vec![("number", number.to_string()), ("kid", kid)])
            }
        };
        Self {
            code: "NUC_AUD_BROKEN",
            case,
            about: path,
            values,
        }
    }

    /// What happened with what did not, and what to do.
    fn said(&self, words: &Words) -> (String, String) {
        let part = |name: &str| {
            let key = format!("{}{}.{name}", self.code.to_lowercase(), self.case);
            words.say(&key, &self.values)
        };
        (
            format!("{} {}", part("happened"), part("not_done")),
            part("next"),
        )
    }

    fn document(&self, words: &Words) -> Value {
        let (happened, next) = self.said(words);
        json!({
            "code": self.code,
            "class": match self.code {
                "NUC_DEL_COMMAND" => "invalid",
                "NUC_DEL_STATE_NEWER" => "conflict",
                "NUC_STO_UNAVAILABLE" => "unavailable",
                _ => "internal",
            },
            "about": self.about,
            "message": happened,
            "what_to_do": next,
        })
    }
}
