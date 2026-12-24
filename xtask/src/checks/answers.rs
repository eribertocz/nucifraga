//! What a check answers, and how it is told.

use std::io::Write;

use super::{Check, Context, Place};
use crate::finding::Finding;
use crate::problem::Problem;

/// What a check answers. It passes only if it was made whole and found nothing.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Answer {
    Found(Vec<Finding>),
    /// What this computer cannot prove, and the CI does.
    NotHere(String),
}

impl Answer {
    /// What was found is told before what is missing.
    pub(super) fn of(findings: Vec<Finding>, missing: &[&str]) -> Self {
        if findings.is_empty() && !missing.is_empty() {
            Self::NotHere(missing.join("; "))
        } else {
            Self::Found(findings)
        }
    }
}

pub(super) fn found(rule: &'static str, place: &str, reason: impl Into<String>) -> Answer {
    Answer::Found(vec![Finding::new(rule, place, reason)])
}

/// Runs these checks, all of them although one fails, and tells each answer. It gives how many did not pass.
/// It fails only if it cannot write.
pub(crate) fn run(
    checks: &[&Check],
    context: &Context,
    screen: &mut impl Write,
) -> std::io::Result<usize> {
    let mut failed: usize = 0;
    for check in checks {
        let lines = told((check.judge)(context), context.place);
        if lines.is_empty() {
            writeln!(screen, "ok     {}", check.name)?;
        } else if context.place == Place::Here
            && lines.iter().all(|line| line.starts_with(NOT_HERE))
        {
            writeln!(screen, "ok     {}, {}", check.name, lines.join("; "))?;
        } else {
            failed = failed.saturating_add(1);
            writeln!(screen, "FAILS  {}", check.name)?;
            for line in lines {
                writeln!(screen, "       {line}")?;
            }
        }
    }
    Ok(failed)
}

const NOT_HERE: &str = "not proved here: ";

/// In the CI nothing is left without proof.
fn told(answer: Result<Answer, Problem>, place: Place) -> Vec<String> {
    match answer {
        Ok(Answer::Found(findings)) => findings.iter().map(Finding::to_string).collect(),
        Ok(Answer::NotHere(reason)) if place == Place::Here => vec![format!("{NOT_HERE}{reason}")],
        Ok(Answer::NotHere(reason)) => vec![format!("it could not be proved: {reason}")],
        Err(problem) => vec![format!("it could not be made: {problem}")],
    }
}
