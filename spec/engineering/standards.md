# Standards

## Purpose

State how code is written so that anybody can change it without fear.

**Depends on:** `../architecture/overview.md`, `technology.md`.

## ENG-1 Code

- **ENG-1.1.** One responsibility by file; at most 500 lines [Default]. A function that needs a comment to say what it does is divided or renamed.
- **ENG-1.2.** Names say what a thing is in the words of the glossary. No abbreviations.
- **ENG-1.3.** Impossible states cannot be written: own types for each identifier, unit and label; no `bool` in public parameters.
- **ENG-1.4.** Errors are values with a code of ERR. None is swallowed.
- **ENG-1.5.** Time, chance, network and disk enter by ports (ARC-2.2). Everything can be repeated in a test with the same result.
- **ENG-1.6.** Every wait has a limit, every queue a maximum and every task an owner that ends it.
- **ENG-1.7.** Comments say why. Public functions say what they promise and when they fail.
- **ENG-1.8.** No code without use, no option without who asks for it, no "for later".
- **ENG-1.9.** Prompts are code: in files with version, reviewed, with their exam. None is built by joining loose text.
- **ENG-1.10.** Texts for persons are in catalogs, never in code.

## ENG-2 Repository

| Folder | Content |
|---|---|
| `spec/` | This specification |
| `crates/` | One folder by crate (ARC-2) |
| `pieces/` | Screens |
| `contracts/` | Schemas, examples and test kit |
| `packs/` | Knowledge by language and version (EXP-2) |
| `exams/` | Tasks for models, attacks and their expected result |
| `models/` | Executable models of the design |
| `coverage/` | Rules of each version (RDM-3.1) |
| `plans/` | What each version builds (RDM-3.2) |
| `verify/` | The separate verifier, which uses no crate of the service (THR-7.6) |
| `tools/` | Checks of this specification, until `xtask` does them |
| `xtask/` | Tools of the repository |

- **ENG-2.1.** `AGENTS.md` says in one page what a person or an agent must read to change something.
