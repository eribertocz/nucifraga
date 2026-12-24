# Connections in general

## Purpose

State what every connection to a module has in common.

**Depends on:** `../kernel/capabilities.md`, `../behavior/identity.md`, `../reference/parity-ledger.md`, `../requests.md`.

## CNX-1 Rules

- **CNX-1.1.** Only published contracts are used: a door, a document or a hosted piece. Never a private file, an internal table or a screen read by a program.
- **CNX-1.2.** A connection translates between the module's contract and the typed capabilities. It decides nothing, holds no business rule and contains no AI.
- **CNX-1.3.** Every answer of a module is validated against that module's schema and gets its label (FLW-1) at the border. What does not validate is discarded with `NUC_CNX_CONTRACT`.
- **CNX-1.4.** An unknown field is ignored; an unknown value of a closed list is an error, never the nearest known one.
- **CNX-1.5.** Each release names the versions of each module it was tested with. With another version of the same major contract it works with what matches; what does not match becomes `awaited`.
- **CNX-1.6.** Every call has a time limit, can be cancelled, and carries the mission's `traceparent`, so that one mission can be followed through all modules.
- **CNX-1.7.** The error of a module reaches the person with the module's own words and what can be done about it.
- **CNX-1.8.** When a module lacks something, Nucifraga does not imitate it: it works without it, says so, and the lack goes to `../requests.md`.

- **CNX-1.9.** **A handoff is followed to its end.** Opening the place leaves the proposal as `handed`. Nucifraga reads the target again when the person says "Done", when they return to it and once a day, and tells whether it became what was prepared. A handoff left undone is reminded once. Before offering it, Nucifraga checks that the place can be finished on this device. If not, it says so, leaves it in "For you" and it is opened on the computer.
- **CNX-1.10.** **Two checks of each way.** The ledger is compared with the module's list of functions, and each `direct` row also with what the module allows to a program. One without permission becomes `handoff`.
- **CNX-1.11.** **Simulated neighbor.** Each connection is tested against a double of the module made from its published schemas and examples, that also answers late, twice, cut, with an unknown error or not at all; and every night against the module's latest release.
- **CNX-1.12.** What the person notices when a module is missing is stated in ARC-4 and tested by turning each one off.

## CNX-2 The complete circle

One mission may cross every module. "Why did the margin fall, and fix it":

| Step | Module | Level |
|---|---|---|
| The figure and its split | Accipiter | `observe` |
| Was the data complete? A load brought duplicates | Mergus | `observe` |
| A correction with its test, tried on a branch | Mergus | `prepare` |
| Which metrics and dashboards change, before and after | Accipiter, Ceyx | `observe` |
| A person reviews and accepts | Where the project is reviewed | `change` |
| The figure again, with its new receipt | Accipiter | `observe` |
| A warning mark in the affected dashboard | Ceyx, as a proposal | `prepare` |

## Codes

`NUC_CNX_CONTRACT`, `NUC_CNX_VERSION`, `NUC_CNX_UNAVAILABLE`, `NUC_CNX_TIMEOUT`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A module answers with a missing field | `NUC_CNX_CONTRACT`; the mission states an unknown | CNX-1.3 |
| 2 | A newer minor version adds a field | Works | CNX-1.4 |
| 3 | A function the installed version lacks | `awaited`, with the version that brings it | CNX-1.5 |
| 4 | A person publishes something different from what was prepared | It says so, without judging it | CNX-1.9 |
