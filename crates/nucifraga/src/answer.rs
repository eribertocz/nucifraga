//! What a command answers: a report, or the same in sentences (OPS-1.3, TXT-1.1).

use nucifraga_contracts::types::report_1::{Report, ReportFinding};
use nucifraga_contracts::{Code, List, Shape, Text, Whole, Word};

use crate::broken::Broken;
use crate::texts::{Catalog, Value, shortened};

/// The most errors, and the most notes, that a report admits.
const MOST: usize = 1_000;

/// An error, still without language.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fault {
    code: Code,
    key: String,
    about: String,
    values: Vec<(&'static str, Value)>,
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
    faults: Vec<Fault>,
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
            about: shortened(about),
            values,
        }
    }

    /// What happened with what did not, and what to do.
    fn said(&self, catalog: &Catalog) -> Result<(String, String), Broken> {
        let part = |part: &str| catalog.fill(&format!("{}.{part}", self.key), &self.values);
        let message = format!("{} {}", part("happened")?, part("not_done")?);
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
            Code::DelConfiguration | Code::StoKey => 3,
            Code::StoLocked | Code::StoUnavailable | Code::DelStateNewer => 4,
            Code::StoDamaged => 5,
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

impl Note {
    /// The text of a key of the catalog, with what fills it.
    pub fn new(key: &'static str, values: Vec<(&'static str, Value)>) -> Self {
        Self { key, values }
    }
}

impl Answer {
    /// The errors, and the notes with the sentence of the end, which is the last one. A report admits 1,000 of each:
    /// of more, the first ones are said, and of the notes, how many are left.
    pub fn new(command: &'static str, mut faults: Vec<Fault>, mut notes: Vec<Note>) -> Self {
        faults.truncate(MOST);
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

    /// The code with which the command ends: that of the first error.
    pub fn exit(&self) -> u8 {
        self.faults.first().map_or(0, Fault::exit)
    }

    /// One `nucifraga.report`, in one line.
    ///
    /// # Errors
    ///
    /// The program has a mistake: a text is missing, or the report does not admit it.
    pub fn json(&self, catalog: &Catalog) -> Result<String, Broken> {
        let findings = self.faults.iter().map(|fault| fault.finding(catalog));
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
        for fault in &self.faults {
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
