//! The commands of `cargo xtask`.

use std::io::Write;

use crate::change::{Branch, only_text};
use crate::checks::{self, Check, Context, LIST, WATCH};
use crate::contracts::write_types;
use crate::dependencies::write_notices;
use crate::problem::Problem;
use crate::release;

const HELP: &str = "\
cargo xtask check [part]...  every check, or only these parts
cargo xtask notices          writes NOTICES again
cargo xtask types            writes the types of the contracts again
cargo xtask builds           whether the change has something to build, for the CI
cargo xtask release ...      what is delivered with a version; alone, its commands
cargo xtask watch            what is looked at each week in the libraries";

/// How a command ended.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Ended {
    Well,
    Badly,
}

/// It fails if the command does not exist, cannot do its work or cannot write.
pub(crate) fn run(
    arguments: &[String],
    context: &Context,
    screen: &mut impl Write,
) -> Result<Ended, Problem> {
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["check", parts @ ..] => verdict(&chosen(parts)?, context, screen),
        ["notices"] => write_notices(&context.repository).map(|()| Ended::Well),
        ["types"] => write_types(&context.repository).map(|()| Ended::Well),
        ["builds"] => {
            let change = context.change()?;
            let builds = change.branch == Branch::Main || !only_text(&change.files);
            write(screen, &format!("builds={builds}")).map(|()| Ended::Well)
        }
        ["release"] => write(screen, release::HELP).map(|()| Ended::Well),
        ["release", rest @ ..] => {
            let findings = release::run(rest, context, screen)?;
            for finding in &findings {
                write(screen, &finding.to_string())?;
            }
            Ok(if findings.is_empty() {
                Ended::Well
            } else {
                Ended::Badly
            })
        }
        ["watch"] => verdict(&WATCH.iter().collect::<Vec<_>>(), context, screen),
        [] => write(screen, HELP).map(|()| Ended::Well),
        _ => Err(Problem::new(
            words.join(" "),
            format!("this command does not exist\n{HELP}"),
        )),
    }
}

fn verdict(
    checks: &[&Check],
    context: &Context,
    screen: &mut impl Write,
) -> Result<Ended, Problem> {
    let failed =
        checks::run(checks, context, screen).map_err(|error| Problem::new("the screen", error))?;
    Ok(if failed == 0 {
        Ended::Well
    } else {
        Ended::Badly
    })
}

/// The parts with these names, or all of them.
fn chosen(parts: &[&str]) -> Result<Vec<&'static Check>, Problem> {
    if parts.is_empty() {
        return Ok(LIST.iter().collect());
    }
    let known = || LIST.map(|check| check.name).join(", ");
    parts
        .iter()
        .map(|part| {
            let check = LIST.iter().find(|check| check.name == *part);
            check.ok_or_else(|| {
                Problem::new(
                    *part,
                    format!("there is no such part. There are: {}", known()),
                )
            })
        })
        .collect()
}

fn write(screen: &mut impl Write, text: &str) -> Result<(), Problem> {
    writeln!(screen, "{text}").map_err(|error| Problem::new("the screen", error))
}

#[cfg(test)]
mod tests;
