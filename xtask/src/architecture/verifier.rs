//! The separate verifier is worth something because it shares nothing with the service (THR-7.6, ARC-2.3).

use super::Member;
use crate::finding::Finding;

/// The crate, and its only place.
pub(crate) const NAME: &str = "nucifraga-verify";
pub(crate) const FOLDER: &str = "verify";

/// The only libraries that it names, also in its tests.
const LIBRARIES: [&str; 2] = ["aws-lc-rs", "serde_json"];

/// It names no crate of ours, and none of ours names it.
pub(super) fn check(members: &[Member]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for member in members {
        for named in &member.dependencies {
            let reason = if member.name != NAME {
                if named.name != NAME {
                    continue;
                }
                format!("it names {NAME}, which shares nothing with the other crates")
            } else if named.source.is_none() {
                format!(
                    "it names {}, and it shares nothing with our crates",
                    named.name
                )
            } else if LIBRARIES.contains(&named.name.as_str()) {
                continue;
            } else {
                let libraries = LIBRARIES.join("` and `");
                format!(
                    "it names `{}`, and it may name only `{libraries}`",
                    named.name
                )
            };
            findings.push(Finding::new("ARC-2.3", &member.name, reason));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use crate::architecture::{Order, check_crates, check_libraries, read_members};
    use crate::finding::Finding;
    use crate::source::sources;
    use crate::tests::invented::{Invented, assert_one, this_repository};

    /// What the whole check says of a workspace with the verifier and one crate of ours, and what each one names.
    fn check(of_verifier: &str, of_ours: &str) -> Vec<Finding> {
        let manifest = |name: &str, named: &str| {
            format!("[package]\nname = \"{name}\"\nedition = \"2024\"\n{named}\n")
        };
        let workspace = "[workspace]\nresolver = \"3\"\nmembers = [\"crates/*\", \"verify\"]\n";
        let invented = Invented::new(&[
            ("Cargo.toml", workspace),
            (
                "verify/Cargo.toml",
                &manifest("nucifraga-verify", of_verifier),
            ),
            ("verify/src/lib.rs", ""),
            (
                "crates/nucifraga-audit/Cargo.toml",
                &manifest("nucifraga-audit", of_ours),
            ),
            ("crates/nucifraga-audit/src/lib.rs", ""),
        ]);
        let order = Order::read(&this_repository()).unwrap();
        let members = read_members(&invented.repository).unwrap();
        let sources = sources(&invented.repository.pages().unwrap(), &[]);
        let mut findings = check_crates(&order, &members, invented.repository.root());
        findings.extend(check_libraries(&order, &members, &sources));
        findings
    }

    #[test]
    fn arc_2_3_the_verifier_names_its_two_libraries_and_nothing_else() {
        let good = "[dependencies]\naws-lc-rs = \"=1.20.0\"\nserde_json = \"=1.0.157\"";
        assert!(check(good, "").is_empty());
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let another = format!("[{kind}]\nserde = \"=1.0.230\"");
            assert_one(
                &check(&another, ""),
                &["ARC-2.3", "nucifraga-verify", "`serde`"],
            );
            let ours =
                format!("[{kind}]\nnucifraga-audit = {{ path = \"../crates/nucifraga-audit\" }}");
            assert_one(
                &check(&ours, ""),
                &["ARC-2.3", "nucifraga-verify", "nucifraga-audit"],
            );
        }
    }

    #[test]
    fn arc_2_3_a_crate_of_ours_that_names_the_verifier_is_refused() {
        let it = "[dev-dependencies]\nnucifraga-verify = { path = \"../../verify\" }";
        let findings = check("", it);
        let told: Vec<String> = findings.iter().map(Finding::to_string).collect();
        let named =
            |one: &String| one.contains("nucifraga-audit") && one.contains("nucifraga-verify");
        assert!(!told.is_empty() && told.iter().all(named), "{told:?}");
        assert!(told[0].contains("ARC-2.3"), "{told:?}");
    }
}
