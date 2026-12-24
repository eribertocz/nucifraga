//! Gives a text of Rust the format of the repository.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::problem::Problem;

const TOOL: &str = "rustfmt";

/// It fails if the text is not Rust.
pub(super) fn format(code: &str) -> Result<String, Problem> {
    let problem = |error: std::io::Error| Problem::new(TOOL, error);
    let mut child = Command::new(TOOL)
        .args(["--edition", "2024", "--emit", "stdout"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(problem)?;
    // It reads all before it writes, and it sees the end when this side is closed.
    if let Some(mut input) = child.stdin.take() {
        input.write_all(code.as_bytes()).map_err(problem)?;
    }
    let output = child.wait_with_output().map_err(problem)?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|error| Problem::new(TOOL, error))
    } else {
        let errors = String::from_utf8_lossy(&output.stderr);
        Err(Problem::new(TOOL, format!("{errors}\n{code}")))
    }
}
