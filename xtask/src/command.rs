//! The commands of `cargo xtask`.

use std::io::Write;

use crate::change::{Branch, only_text};
use crate::checks::{self, Answer, Check, Context, LIST};
use crate::dependencies::write_notices;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::version::check_tag;

const HELP: &str = "\
cargo xtask check [part]...  every check, or only these parts
cargo xtask notices          writes NOTICES again
cargo xtask builds           whether the change has something to build, for the CI
cargo xtask tag <tag>        whether a tag may be published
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
        ["check", parts @ ..] => check(parts, context, screen),
        ["notices"] => write_notices(&context.repository).map(|()| Ended::Well),
        ["builds"] => {
            let change = context.change()?;
            let builds = change.branch == Branch::Main || !only_text(&change.files);
            write(screen, &format!("builds={builds}")).map(|()| Ended::Well)
        }
        ["tag", tag] => tell(check_tag(tag).as_slice(), screen),
        ["watch"] => match checks::watch_libraries(context)? {
            Answer::Found(findings) => tell(&findings, screen),
            Answer::NotHere(reason) => Err(Problem::new("watch", reason)),
        },
        [] => write(screen, HELP).map(|()| Ended::Well),
        _ => Err(Problem::new(
            words.join(" "),
            format!("this command does not exist\n{HELP}"),
        )),
    }
}

fn check(parts: &[&str], context: &Context, screen: &mut impl Write) -> Result<Ended, Problem> {
    let chosen = chosen(parts)?;
    let failed =
        checks::run(&chosen, context, screen).map_err(|error| Problem::new("the screen", error))?;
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

fn tell(findings: &[Finding], screen: &mut impl Write) -> Result<Ended, Problem> {
    for finding in findings {
        write(screen, &finding.to_string())?;
    }
    Ok(if findings.is_empty() {
        Ended::Well
    } else {
        Ended::Badly
    })
}

fn write(screen: &mut impl Write, text: &str) -> Result<(), Problem> {
    writeln!(screen, "{text}").map_err(|error| Problem::new("the screen", error))
}

#[cfg(test)]
mod tests;
