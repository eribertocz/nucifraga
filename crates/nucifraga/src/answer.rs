//! What a command answers: a report, or the same in sentences (OPS-1.3, TXT-1.1).

use nucifraga_contracts::types::report_1::{Report, ReportFinding};
use nucifraga_contracts::{Code, List, Shape, Text, Whole, Word};
use nucifraga_ports::StoredPath;

use crate::broken::Broken;
use crate::commands::PROBE;
use crate::texts::{Catalog, Value, shortened};

/// The most errors, and the most notes, that a report admits.
const MOST: usize = 1_000;

/// An error, still without language.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fault {
    code: Code,
    key: String,
    /// The key of the text that says what did not happen, if it is not that of its case.
    not_done: Option<&'static str>,
    about: String,
    values: Vec<(&'static str, Value)>,
}

/// The errors that are found. Of more than a report admits, only how many there are: a file may have too many for the
/// memory (ENG-1.14).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Faults {
    first: Vec<Fault>,
    count: usize,
}

/// A text that is no fault.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Note {
    key: &'static str,
    values: Vec<(&'static str, Value)>,
}

/// All that a command says when it ends.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Answer {
    command: &'static str,
    faults: Faults,
    notes: Vec<Note>,
}

impl Fault {
    /// An error of a code, in one of its cases or in the only one, `""`. `about` is the key or the path of which it
    /// speaks.
    pub fn new(code: Code, case: &str, about: &str, values: Vec<(&'static str, Value)>) -> Self {
        let code_key = code.word().to_lowercase();
        let key = match case {
            "" => code_key,
            case => format!("{code_key}.{case}"),
        };
        Self {
            code,
            key,
            not_done: None,
            about: shortened(about),
            values,
        }
    }

    /// That something failed inside, which never should.
    pub(crate) fn inside() -> Self {
        Self::new(Code::ApiInternal, "in-a-command", "", Vec::new())
    }

    /// The same error, of something inside the storage, whose path is never cut (TXT-1.5).
    #[must_use]
    pub fn of_stored(mut self, path: &StoredPath) -> Self {
        path.as_str().clone_into(&mut self.about);
        self
    }

    pub(crate) fn code(&self) -> Code {
        self.code
    }

    /// What happened with what did not, and what to do.
    pub(crate) fn said(&self, catalog: &Catalog) -> Result<(String, String), Broken> {
        let part = |part: &str| catalog.fill(&format!("{}.{part}", self.key), &self.values);
        let not_done = match self.not_done {
            Some(key) => catalog.fill(key, &self.values),
            None => part("not_done"),
        };
        let message = format!("{} {}", part("happened")?, not_done?);
        Ok((message, part("next")?))
    }

    fn finding(&self, catalog: &Catalog) -> Result<ReportFinding, Broken> {
        let (message, what_to_do) = self.said(catalog)?;
        Ok(ReportFinding {
            about: Text::as_it_came(self.about.clone())?,
            class: self.code.class(),
            code: self.code.text(),
            message: Text::ours(&message)?,
            what_to_do: Text::ours(&what_to_do)?,
        })
    }

    /// The code of exit of a command that ends with it (OPS-1.1).
    fn exit(&self) -> u8 {
        match self.code {
            Code::DelCommand | Code::DelCommandLater => 2,
            Code::DelConfiguration | Code::StoKey | Code::StoNotConditional => 3,
            Code::AudCannotRecord
            | Code::DelStateNewer
            | Code::StoLocked
            | Code::StoUnavailable => 4,
            Code::AudBroken | Code::StoDamaged => 5,
            Code::AudNoOutsideCopy => 6,
            Code::ApiInternal
            | Code::ApiRoute
            | Code::DelListen
            | Code::DelNotAnswering
            | Code::LimTooLarge
            | Code::StoNothingKept
            | Code::StoNotEmpty => 1,
        }
    }
}

impl Faults {
    /// Adds one, after the others.
    pub fn push(&mut self, fault: Fault) {
        self.count = self.count.saturating_add(1);
        if self.first.len() < MOST {
            self.first.push(fault);
        }
    }

    /// The same without these.
    #[must_use]
    pub(crate) fn without(&self, ignored: &[Fault]) -> Self {
        let mut faults = self.clone();
        faults.first.retain(|fault| !ignored.contains(fault));
        let removed = self.first.len().saturating_sub(faults.first.len());
        faults.count = faults.count.saturating_sub(removed);
        faults
    }

    /// The same, but those of these cases say this text in the place of what did not happen.
    #[must_use]
    pub(crate) fn saying_instead(mut self, cases: &[&str], text: &'static str) -> Self {
        for fault in &mut self.first {
            if cases.contains(&fault.key.as_str()) {
                fault.not_done = Some(text);
            }
        }
        self
    }

    /// How many were found.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The first ones, as many as are kept.
    pub(crate) fn first(&self) -> &[Fault] {
        &self.first
    }

    /// The code with which a command that found them ends: that of the first one.
    pub(crate) fn exit(&self) -> u8 {
        self.first.first().map_or(0, Fault::exit)
    }
}

impl From<Fault> for Faults {
    fn from(fault: Fault) -> Self {
        let mut faults = Self::default();
        faults.push(fault);
        faults
    }
}

impl Note {
    /// The text of a key of the catalog, with what fills it.
    pub fn new(key: &'static str, values: Vec<(&'static str, Value)>) -> Self {
        Self { key, values }
    }
}

impl Answer {
    /// The errors, and the notes with the sentence of the end, which is the last one. Of more notes than a report
    /// admits, the first ones are said, and how many are left.
    pub fn new(command: &'static str, faults: Faults, mut notes: Vec<Note>) -> Self {
        if notes.len() > MOST {
            let end = notes.split_off(notes.len().saturating_sub(1));
            let left = notes.split_off(MOST.saturating_sub(2)).len();
            let count = Value::Whole(left.to_string());
            notes.push(Note::new("notes.more", vec![("count", count)]));
            notes.extend(end);
        }
        Self {
            command,
            faults,
            notes,
        }
    }

    /// The code with which the command ends: that of the first error. `probe` has only one for all of them (OPS-1.2).
    pub fn exit(&self) -> u8 {
        match self.faults.exit() {
            0 => 0,
            _ if self.command == PROBE && !self.is_badly_written() => 1,
            exit => exit,
        }
    }

    fn is_badly_written(&self) -> bool {
        self.faults
            .first
            .iter()
            .any(|fault| fault.code == Code::DelCommand)
    }

    /// The command that it is of.
    pub(crate) fn command(&self) -> &'static str {
        self.command
    }

    pub(crate) fn faults(&self) -> &Faults {
        &self.faults
    }

    /// One `nucifraga.report`, in one line.
    ///
    /// # Errors
    ///
    /// The program has a mistake: a text is missing, or the report does not admit it.
    pub fn json(&self, catalog: &Catalog) -> Result<String, Broken> {
        let findings = self.faults.first.iter().map(|fault| fault.finding(catalog));
        let notes = self.notes(catalog)?;
        let notes = notes.iter().map(|note| Text::ours(note));
        let report = Report {
            command: Text::ours(self.command)?,
            contract_version: Text::ours("1.0.0")?,
            exit_code: Whole::new(self.exit().into())?,
            findings: List::new(findings.collect::<Result<_, _>>()?)?,
            notes: List::new(notes.collect::<Result<_, _>>()?)?,
            version: Text::ours(env!("CARGO_PKG_VERSION"))?,
        };
        let json = report.to_json().canonical();
        Ok(format!("{}\n", String::from_utf8_lossy(&json)))
    }

    /// Each error in one line, then the notes.
    ///
    /// # Errors
    ///
    /// The program has a mistake: a text is missing.
    pub fn sentences(&self, catalog: &Catalog) -> Result<String, Broken> {
        let mut lines = Vec::new();
        for fault in &self.faults.first {
            let (message, what_to_do) = fault.said(catalog)?;
            lines.push(format!("{} {message} {what_to_do}", fault.code.word()));
        }
        lines.extend(self.notes(catalog)?);
        lines.push(String::new());
        Ok(lines.join("\n"))
    }

    fn notes(&self, catalog: &Catalog) -> Result<Vec<String>, Broken> {
        let notes = self.notes.iter();
        notes
            .map(|note| catalog.fill(note.key, &note.values))
            .collect()
    }
}
