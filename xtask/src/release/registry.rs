//! Whether the registry has already the image of a version: its number is used once, also if it was cut there (CIN-2.1).

use std::process::Command;

use crate::finding::Finding;
use crate::problem::Problem;
use crate::process::Ended;

/// Runs a program to its end. In the tests, nothing goes out of the computer.
pub(super) type Run<'a> = &'a mut dyn FnMut(&mut Command) -> Result<Ended, Problem>;

/// How a registry says that it does not have it. Any other failure, as not being let in, says nothing.
const ABSENT: [&str; 2] = ["manifest unknown", "name unknown"];

/// It fails if the registry does not say clearly that it does not have it: that is never taken as a no.
pub(super) fn check_unused(image: &str, run: Run<'_>) -> Result<Option<Finding>, Problem> {
    let mut skopeo = Command::new("skopeo");
    skopeo.args(["inspect", "--raw", &format!("docker://{image}")]);
    let ended = run(&mut skopeo)?;
    if ended.success {
        let reason =
            "the registry has it already: this number is used, and it needs another version";
        return Ok(Some(Finding::new("CIN-2.2", image, reason)));
    }
    if ABSENT.iter().any(|words| ended.errors.contains(words)) {
        return Ok(None);
    }
    let reason = format!(
        "the registry does not say whether it has it\n{}",
        ended.errors.trim()
    );
    Err(Problem::new(image, reason))
}

#[cfg(test)]
mod tests {
    use super::check_unused;
    use crate::process::Ended;
    use crate::tests::invented::assert_one;

    fn asked(success: bool, errors: &str) -> Result<Vec<crate::finding::Finding>, String> {
        let mut run = |_: &mut std::process::Command| {
            Ok(Ended {
                success,
                output: String::new(),
                errors: errors.to_owned(),
            })
        };
        check_unused("ghcr.io/a/b:0.1.0", &mut run)
            .map(Vec::from_iter)
            .map_err(|problem| problem.to_string())
    }

    #[test]
    fn cin_2_2_an_image_that_the_registry_has_uses_its_number() {
        assert_one(&asked(true, "").unwrap(), &["ghcr.io/a/b:0.1.0", "CIN-2.2"]);
        for absent in [
            "manifest 0.1.0 in ghcr.io/a/b: manifest unknown",
            "name unknown",
        ] {
            assert_eq!(asked(false, absent).unwrap().len(), 0, "{absent}");
        }
    }

    #[test]
    fn cin_2_2_a_registry_that_does_not_say_it_clearly_is_not_taken_as_a_no() {
        for unclear in [
            "Requesting bearer token: invalid status code from registry 403 (Forbidden)",
            "dial tcp 127.0.0.1:5999: connect: connection refused",
            "unauthorized",
            "",
        ] {
            let refused = asked(false, unclear).unwrap_err();
            assert!(refused.contains("does not say"), "{refused}");
        }
    }
}
