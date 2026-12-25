//! The smallest repository in which `cargo xtask check repository` finds nothing.
//!
//! The tests begin from it and not from this repository, so that a good change of `spec/` alone never makes one fail
//! (FLU-1.4): there each side of what is compared is written by the test.

pub(crate) const TECHNOLOGY: (&str, &str) = (
    "spec/engineering/technology.md",
    "## TEC-2 Libraries of the service

| Library | Version | Used for | Discarded |
|---|---|---|---|
| jiff | 1.1.1 | a | b |
| zeroize | 1.9.2 | a | b |

Only for tests: proptest 1.12.0.

- **TEC-4.5.** Those of one person:

| Library | Way out |
|---|---|
| jiff | Another one |
",
);

pub(crate) const OVERVIEW: (&str, &str) = (
    "spec/architecture/overview.md",
    "## ARC-2 Components

| Layer | Crate | Owns |
|---|---|---|
| 3 | `nucifraga-kernel` | a |
| 5 | `nucifraga-memory`, `-map` | a |
| 7 | `nucifraga-engine` | a |
| 8 | `nucifraga-store` | a |
| 10 | `nucifraga` | a |
",
);

pub(crate) const ORDER: (&str, &str) = (
    "architecture/order.toml",
    "[[layer]]
number = 3
crates = [\"nucifraga-kernel\"]
[[layer]]
number = 5
crates = [\"nucifraga-memory\", \"nucifraga-map\"]
[[layer]]
number = 7
crates = [\"nucifraga-engine\"]
[[layer]]
number = 8
crates = [\"nucifraga-store\"]
[[layer]]
number = 10
crates = [\"nucifraga\"]
[[shared]]
library = \"zeroize\"
from_layer = 0
[trusted]
crates = [\"nucifraga-kernel\"]
maximum = 12000
[marked]
files = []
maximum = 6000
[two_reviews]
crates = [\"nucifraga-store\"]
libraries = [\"aws-lc-rs\"]
",
);

pub(crate) const MANIFEST: (&str, &str) = (
    "Cargo.toml",
    "[workspace]
resolver = \"3\"
members = [\"[cx][rt]a*/nucifraga*\"]
[workspace.package]
repository = \"https://github.com/invented/invented\"
[workspace.dependencies]
zeroize = \"=1.9.2\"
[workspace.lints.rust]
unused = \"deny\"
",
);

/// One row of each table that has texts, and one table that has none.
pub(crate) const TEXTS: (&str, &str) = (
    "spec/reference/texts.md",
    "## TXT-2 Errors

| Code, case | Part | English | Spanish |
|---|---|---|---|
| `NUC_A`, one thing, new | happened | One. | Uno. |
| | next | Two. | Dos. |
| `NUC_B` | happened | Three. | Tres. |

## TXT-3 Commands

| Key | English | Spanish |
|---|---|---|
| `check.ok` | Four. | Cuatro. |

## TXT-4 Keys

| Key of the configuration | Since | English | Spanish |
|---|---|---|---|
| `server.port` | 0.1 | { file = \"path\" } | { file = \"ruta\" } |

| Argument of a command | Since | English | Spanish |
|---|---|---|---|
| `new key file` | 0.1 | Five | Cinco |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | One | Two | A |
",
);

pub(crate) const ENGLISH: (&str, &str) = (
    "crates/nucifraga/src/texts/en.toml",
    "[nuc_a.one-thing-new]
happened = \"One.\"
next = \"Two.\"
[nuc_b]
happened = \"Three.\"
[check]
ok = \"Four.\"
[admitted.server]
port = \"{ file = \\\"path\\\" }\"
[argument]
new-key-file = \"Five\"
",
);

pub(crate) const SPANISH: (&str, &str) = (
    "crates/nucifraga/src/texts/es.toml",
    "[nuc_a.one-thing-new]
happened = \"Uno.\"
next = \"Dos.\"
[nuc_b]
happened = \"Tres.\"
[check]
ok = \"Cuatro.\"
[admitted.server]
port = \"{ file = \\\"ruta\\\" }\"
[argument]
new-key-file = \"Cinco\"
",
);

const ROBOT: &str = "version: 2
updates:
  - package-ecosystem: cargo
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
  - package-ecosystem: github-actions
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
";

/// Its other files.
const OTHERS: [(&str, &str); 24] = [
    ("README.md", "One"),
    ("CONTRIBUTING.md", "One"),
    ("SECURITY.md", "Report a vulnerability"),
    ("CHANGELOG.md", "## Unreleased"),
    ("LICENSE", "Apache License"),
    ("NOTICES", ""),
    ("AGENTS.md", "`.claude/handoff.md` `.claude/lessons.md`"),
    (".claude/handoff.md", "One"),
    (".claude/lessons.md", "One"),
    (".gitignore", "target\n"),
    (".github/CODEOWNERS", "* @somebody"),
    (
        ".github/PULL_REQUEST_TEMPLATE.md",
        "## Reviews\n\n| Session | Commit | Result |\n",
    ),
    (
        ".github/ISSUE_TEMPLATE/implementation.md",
        "## Rules\n## Tests\n## Files\n",
    ),
    (
        ".github/ISSUE_TEMPLATE/spec-defect.md",
        "## Possible readings",
    ),
    (".github/ISSUE_TEMPLATE/failure.md", "## Version and system"),
    (".github/dependabot.yml", ROBOT),
    (".github/specification-scope.txt", "spec/\nAGENTS.md\n"),
    ("contracts/examples/a-1/valid/one.json", "{}"),
    ("contracts/examples/a-1/invalid/one.json", "{}"),
    ("contracts/examples/a-1/invalid/one.expected.json", "{}"),
    (
        "spec/contracts/README.md",
        "## CON-1 Rules\n\n## CON-2 The list\n\n| Contract | What it is |\n|---|---|\n| `a` | One |\n",
    ),
    (
        "contracts/schemas/a-1.schema.json",
        "{\"properties\": {\"one\": {\"type\": \"integer\"}}}",
    ),
    (
        "spec/engineering/standards.md",
        "## ENG-1 Code\n\n- **ENG-1.1.** One.\n- **ENG-1.8.** One.\n",
    ),
    (
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"nucifraga-libraries\"\nversion = \"0.0.0\"\n",
    ),
];

const CRATES: [(&str, &str); 4] = [
    (
        "crates/nucifraga/Cargo.toml",
        "[package]\nname = \"nucifraga\"\nedition = \"2024\"\n[lints]\nworkspace = true\n",
    ),
    ("crates/nucifraga/src/lib.rs", ""),
    (
        "xtask/nucifraga-libraries/Cargo.toml",
        "[package]\nname = \"nucifraga-libraries\"\nedition = \"2024\"\n[lints]\nworkspace = true\n",
    ),
    (
        "xtask/nucifraga-libraries/src/lib.rs",
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn eng_1_1_one() {}\n}\n",
    ),
];

pub(crate) fn whole() -> Vec<(&'static str, &'static str)> {
    let both_sides = [
        TECHNOLOGY, OVERVIEW, ORDER, MANIFEST, TEXTS, ENGLISH, SPANISH,
    ];
    both_sides.into_iter().chain(OTHERS).chain(CRATES).collect()
}
