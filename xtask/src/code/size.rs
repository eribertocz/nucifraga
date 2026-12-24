//! How long a file and a function may be (ENG-1.1).

use crate::architecture::SizeException;
use crate::finding::Finding;
use crate::source::Source;

const LINES_OF_FILE: usize = 400;
const LINES_OF_FUNCTION: usize = 50;
/// No exception goes beyond it.
const LINES_OF_ANY_FILE: usize = 600;

const RULE: &str = "ENG-1.1";

pub(crate) fn check_size(sources: &[Source], exceptions: &[SizeException]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        let accepted = |function: Option<&str>| {
            exceptions
                .iter()
                .any(|one| one.file == source.path && one.function.as_deref() == function)
        };
        let lines = source.lines_without_tests();
        if lines > LINES_OF_ANY_FILE {
            let reason = format!(
                "{lines} lines; no file passes {LINES_OF_ANY_FILE}, not even with an exception"
            );
            findings.push(Finding::new(RULE, &source.path, reason));
        } else if lines > LINES_OF_FILE && !accepted(None) {
            let reason = format!("{lines} lines, of {LINES_OF_FILE} at most");
            findings.push(Finding::new(RULE, &source.path, reason));
        }
        for function in source.functions() {
            if function.lines > LINES_OF_FUNCTION
                && !function.test
                && !accepted(Some(function.name))
            {
                findings.push(Finding::new(
                    RULE,
                    format!("{}:{}", source.path, function.line),
                    format!(
                        "`{}` has {} lines, of {LINES_OF_FUNCTION} at most",
                        function.name, function.lines
                    ),
                ));
            }
        }
    }
    findings.extend(
        exceptions
            .iter()
            .filter_map(|one| unjustified(one, sources)),
    );
    findings
}

/// An exception without a reason, or of something that is no longer there.
fn unjustified(exception: &SizeException, sources: &[Source]) -> Option<Finding> {
    let source = sources.iter().find(|source| source.path == exception.file);
    let exists = source.is_some_and(|source| {
        let name = exception.function.as_deref();
        name.is_none_or(|name| source.functions().iter().any(|one| one.name == name))
    });
    let reason = if exception.reason.trim().is_empty() {
        "it is excepted without a reason"
    } else if exists {
        return None;
    } else {
        "it is excepted and does not exist"
    };
    Some(Finding::new(RULE, &exception.file, reason))
}
