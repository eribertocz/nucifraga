//! Whether two builds of the same commit are the same program (THR-4.6).

use std::path::Path;

use super::files::read;
use super::platforms::Platform;
use crate::problem::Problem;

/// Where the line of a platform is, beside its program.
pub(super) const FILE: &str = "second-build.txt";

/// How the file of a version ends that has the lines of all the platforms. C6 does not name it, so it has no signature of its
/// own: the checksums have its line.
pub(super) const SECOND_BUILDS: &str = "second-build.txt";

/// The line that is published for a platform: that both are the same, or how much they differ.
pub(super) fn compare(platform: &Platform, first: &Path, second: &Path) -> Result<String, Problem> {
    let program = platform.program();
    let (first, second) = (read(&first.join(&program))?, read(&second.join(&program))?);
    let name = platform.name;
    if first == second {
        return Ok(format!(
            "{name}: the second build gives the same {} bytes\n",
            first.len()
        ));
    }
    let different = first.iter().zip(&second).filter(|(a, b)| a != b).count();
    Ok(format!(
        "{name}: the second build is different: {} bytes and {}, and {different} of those they share\n",
        first.len(),
        second.len()
    ))
}
