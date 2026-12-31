# Standards

## Purpose

State how code is written so that anybody can change it without fear.

**Depends on:** `../architecture/overview.md`, `technology.md`.

## ENG-1 Code

- **ENG-1.1.** One responsibility by file and by function; at most 400 lines and 50 lines, without counting tests, as in the other modules; and no file passes 600, not even with an exception. An exception is in a list with its reason, and only the maintainer accepts it. A function that needs a comment to say what it does is divided or renamed.
- **ENG-1.2.** Names say what a thing is in the words of the glossary. No abbreviations.
- **ENG-1.3.** Impossible states cannot be written: own types for each identifier, unit and label; no `bool` in public parameters.
- **ENG-1.4.** Errors are values with a code of ERR. None is swallowed.
- **ENG-1.5.** Time, chance, network and disk enter by ports (ARC-2.2). Everything can be repeated in a test with the same result.
- **ENG-1.6.** Every wait has a limit, every queue a maximum and every task an owner that ends it.
- **ENG-1.7.** Comments say why. Public functions say what they promise and when they fail.
- **ENG-1.8.** No code without use, no option without who asks for it, no "for later".
- **ENG-1.9.** Prompts are code: in files with version, reviewed, with their exam. None is built by joining loose text.
- **ENG-1.10.** Texts for persons are in catalogs, never in code.
- **ENG-1.11.** **The same input gives the same bytes.** What is stored, signed, compared or shown as a list has an order that this specification gives; the order of a map without order never comes out.
- **ENG-1.12.** No global state that changes. What a function needs, it receives; what it changes, its name says.
- **ENG-1.13.** What holds a secret, a token, a text of a person or a figure does not print its content, not even in an error or a failure of a test.
- **ENG-1.14.** Outside data is turned into an own type at the edge, once, with its limits. Inside, nobody checks it again nor works with loose text.
- **ENG-1.15.** What writes in two places says what happens if it is cut between them, and there is a test that cuts it there.
- **ENG-1.16.** The simplest way that fulfils the rule. An abstraction enters with its second use, except the ports of ARC-2.2.
- **ENG-1.17.** Changing the shape of the code and changing what it does are never in the same commit.
- **ENG-1.18.** What comes out in an unfinished state does not enter the main branch, hidden or not: there are no switches for "still in progress". What is optional for the administrator is configuration, and has its rule.

## ENG-2 Repository

| Folder | Content |
|---|---|
| `spec/` | This specification |
| `.claude/`, `.github/` | How agents work here, templates and CI |
| `crates/` | One folder by crate (ARC-2) |
| `pieces/` | Screens |
| `architecture/` | The order of the crates and its lists (ARC-2), and what the CI downloads (TEC-3.7) |
| `docs/` | The guide, in both languages |
| `packaging/` | What makes the archives and the image (DEL-1) |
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
- **ENG-2.2.** At the root: `README.md`, for who arrives; `AGENTS.md`; `CONTRIBUTING.md`, for who wants to help; `SECURITY.md`, with the private channel; `CHANGELOG.md`; `LICENSE` and `NOTICES`. Templates for an implementation, a defect of the specification, a failure and a change.
- **ENG-2.3.** `CONTRIBUTING.md` takes whoever arrives from an empty computer to every check green with at most three commands, and it is tried in each version by a session without context.

## ENG-3 Changing what is already published

- **ENG-3.1.** What others see (API, formats, commands, configuration, codes, names of measures) is only added to. To take something away, it is announced as API-1.7 says, and goes on working meanwhile with a notice.
- **ENG-3.2.** Each stored format has kept examples of every published version, and each release reads them all.
- **ENG-3.3.** A decision that is hard to undo has its page in `decisions/`: the problem, what was compared, what was chosen, why, and what would make it change. A decision is not edited: another one replaces it.
