//! What a check answers, and how it is told.

use std::io::Write;

use super::{Check, Context, Place};
use crate::finding::Finding;
use crate::problem::Problem;

/// What a check answers. It passes only if it was made whole and found nothing that this change has to correct.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Answer {
    Found(Vec<Finding>),
    /// It passes, and this is still to be brought by another change.
    Told(Vec<Finding>),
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
        let (passes, lines) = told((check.judge)(context), context.place);
        if !passes {
            failed = failed.saturating_add(1);
        }
        writeln!(
            screen,
            "{}  {}",
            if passes { "ok   " } else { "FAILS" },
            check.name
        )?;
        for line in lines {
            writeln!(screen, "       {line}")?;
        }
    }
    Ok(failed)
}

/// Whether it passes, and what is told. In the CI nothing is left without proof.
fn told(answer: Result<Answer, Problem>, place: Place) -> (bool, Vec<String>) {
    let lines = |findings: Vec<Finding>| findings.iter().map(Finding::to_string).collect();
    match answer {
        Ok(Answer::Found(findings)) => (findings.is_empty(), lines(findings)),
        Ok(Answer::Told(findings)) => (true, lines(findings)),
        Ok(Answer::NotHere(reason)) if place == Place::Here => {
            (true, vec![format!("not proved here: {reason}")])
        }
        Ok(Answer::NotHere(reason)) => (false, vec![format!("it could not be proved: {reason}")]),
        Err(problem) => (false, vec![format!("it could not be made: {problem}")]),
    }
}
