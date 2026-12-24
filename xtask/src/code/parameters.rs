//! No `bool` in public parameters (ENG-1.3).

use crate::finding::Finding;
use crate::source::{Kind, Source, Token};

pub(crate) fn check_parameters(sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        for function in source.functions() {
            if function.public && !function.test && receives_bool(function.parameters) {
                findings.push(Finding::new(
                    "ENG-1.3",
                    format!("{}:{}", source.path, function.line),
                    format!(
                        "`{}` receives a `bool`: a type of its own says what it means",
                        function.name
                    ),
                ));
            }
        }
    }
    findings
}

/// What a function that is received gives back, `Fn() -> bool`, is not a parameter.
fn receives_bool(parameters: &[Token]) -> bool {
    let mut previous = "";
    for token in parameters {
        if token.kind == Kind::Word && token.text == "bool" && previous != "->" {
            return true;
        }
        previous = &token.text;
    }
    false
}
