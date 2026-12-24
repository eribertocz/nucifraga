//! The list of contracts is closed: each one that is used has its schema, and each schema its examples (CON-1.3,
//! CON-2.1).

use std::collections::BTreeSet;

use super::{Schema, examples};
use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;
use crate::source::{Kind, Source};

const PAGE: &str = "spec/contracts/README.md";

pub(super) fn check(repository: &Repository, schemas: &[Schema]) -> Result<Vec<Finding>, Problem> {
    let page = repository.read(PAGE)?;
    let list = list(&page);
    if list.is_empty() {
        return Err(Problem::new(PAGE, "the table of CON-2 is not there"));
    }
    let mut findings: Vec<Finding> = schemas
        .iter()
        .filter(|schema| !list.contains(schema.contract.as_str()))
        .map(|schema| {
            let reason = format!("the closed list of {PAGE} does not have it");
            Finding::new("CON-2.1", &schema.path, reason)
        })
        .collect();
    findings.extend(used_without_schema(repository, &list, schemas)?);
    let files = repository.files()?;
    for schema in schemas {
        findings.extend(without_examples(schema, &files));
    }
    Ok(findings)
}

/// The contracts that the first column of the table names.
fn list(page: &str) -> BTreeSet<&str> {
    let section = page
        .split_once("\n## CON-2 ")
        .map_or("", |(_, after)| after);
    let section = section.split("\n## ").next().unwrap_or_default();
    let cells = section
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split('|').next());
    // The first accent was already taken, so the names are the parts in the even places.
    cells
        .flat_map(|cell| cell.split('`').step_by(2))
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .collect()
}

/// The code names a contract of the list, and nobody wrote its schema.
fn used_without_schema(
    repository: &Repository,
    list: &BTreeSet<&str>,
    schemas: &[Schema],
) -> Result<Vec<Finding>, Problem> {
    let mut findings = Vec::new();
    for page in repository.pages()? {
        if !(page.path.starts_with("crates/") && page.path.ends_with(".rs")) {
            continue;
        }
        let source = Source::new(&page);
        let texts = source.tokens.iter().filter(|one| one.kind == Kind::Text);
        for text in texts.filter(|one| list.contains(one.text.as_str())) {
            if !schemas.iter().any(|schema| schema.contract == text.text) {
                findings.push(Finding::new(
                    "CON-2.1",
                    format!("{}:{}", page.path, text.line),
                    format!("it uses `{}`, which has no schema yet", text.text),
                ));
            }
        }
    }
    Ok(findings)
}

/// It asks for a valid one and an invalid one, and for what is expected of each invalid one.
fn without_examples(schema: &Schema, files: &[String]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for kind in ["valid", "invalid"] {
        if examples(schema, kind, files).is_empty() {
            let reason = format!("it has no {kind} example");
            findings.push(Finding::new("CON-1.3", &schema.path, reason));
        }
    }
    for example in examples(schema, "invalid", files) {
        if !files.contains(&example.expected()) {
            let reason = "nothing says which word of the schema refuses it";
            findings.push(Finding::new("CON-1.3", example.path, reason));
        }
    }
    findings
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::check_contracts;
    use super::PAGE;
    use crate::tests::invented::{Invented, assert_one};

    const LIST: &str = "# Contracts\n\n## CON-2 The list\n\n| Contract | What it is |\n|---|---|\n| `a`, `b` | One `c` |\n\n- **CON-2.1.** One\n";
    const VALID: &str = "contracts/examples/a-1/valid/one.json";
    const INVALID: &str = "contracts/examples/a-1/invalid/one.json";
    const EXPECTED: &str = "contracts/examples/a-1/invalid/one.expected.json";

    /// A repository with the contract `a`, with this schema.
    pub(in crate::contracts) fn contract(schema: &str) -> Invented {
        Invented::new(&[
            (PAGE, LIST),
            ("contracts/schemas/a-1.schema.json", schema),
            (VALID, "{}"),
            (INVALID, "{}"),
            (EXPECTED, "{}"),
        ])
    }

    #[test]
    fn con_1_3_every_schema_has_examples_of_both_kinds() {
        for (missing, words) in [
            (VALID, ["CON-1.3", "a-1.schema.json", "no valid example"]),
            (
                INVALID,
                ["CON-1.3", "a-1.schema.json", "no invalid example"],
            ),
            (EXPECTED, ["CON-1.3", INVALID, "which word"]),
        ] {
            let invented = contract("{}");
            assert!(check_contracts(&invented.repository).unwrap().is_empty());
            std::fs::remove_file(invented.repository.root().join(missing)).unwrap();
            assert_one(&check_contracts(&invented.repository).unwrap(), &words);
        }
    }

    #[test]
    fn con_2_1_a_schema_outside_the_list_is_refused() {
        let invented = contract("{}");
        invented.write(&[(PAGE, &LIST.replace("`a`, ", ""))]);
        assert_one(
            &check_contracts(&invented.repository).unwrap(),
            &["CON-2.1", "a-1.schema.json", "closed list"],
        );
        invented.write(&[(PAGE, "# Contracts\n")]);
        assert!(check_contracts(&invented.repository).is_err());
    }

    #[test]
    fn con_2_1_a_contract_used_without_being_written_is_refused() {
        let invented = contract("{}");
        let code = |name: &str| format!("// \"b\"\nconst ONE: &str = \"{name}\";\n");
        for good in ["a", "c"] {
            invented.write(&[("crates/nucifraga/src/lib.rs", &code(good))]);
            assert!(check_contracts(&invented.repository).unwrap().is_empty());
        }
        invented.write(&[("crates/nucifraga/src/lib.rs", &code("b"))]);
        assert_one(
            &check_contracts(&invented.repository).unwrap(),
            &["CON-2.1", "crates/nucifraga/src/lib.rs:2", "`b`"],
        );
    }

    #[test]
    fn con_1_4_the_file_of_a_schema_says_its_major_version() {
        for name in ["a", "a-0", "a-x"] {
            let invented = contract("{}");
            invented.write(&[(&format!("contracts/schemas/{name}.schema.json"), "{}")]);
            assert!(check_contracts(&invented.repository).is_err(), "{name}");
        }
    }
}
