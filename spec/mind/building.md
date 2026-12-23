# Building

## Purpose

State how Nucifraga prepares dashboards, definitions and data changes with the tools of each module.

**Depends on:** `../kernel/approval.md`, `../connections/README.md`.

## BLD-1 In general

- **BLD-1.1.** It first looks for what already exists and proposes reusing it.
- **BLD-1.2.** It works on a draft of the owning module, rehearses, corrects what the module's own check reports, at most 5 rounds, and only then proposes.
- **BLD-1.3.** It states the purpose of what it builds: which question it answers and for whom.

- **BLD-1.4.** What is written in the language of a module follows `expertise.md`.

## BLD-2 By module

| What | How | Ends with |
|---|---|---|
| Dashboard | Ceyx's edits on a draft, its check without errors | A draft ready to publish: approved here, or in Ceyx until REQ-4.4 |
| Metric or definition | A draft of the model, validated, with affected figures before and after | A proposal in the place where the model is kept |
| Cleaning or pipeline | A branch of the Mergus project with its tests, tried on isolated data | A change that a person reviews and joins |

- **BLD-2.1.** A data change always brings a test that fails before and passes after.
- **BLD-2.2.** Code for Mergus is text for Mergus's own checks and a person's review. Nucifraga never runs it; asking Mergus to try it follows APR-3.5.
- **BLD-2.3.** Two metrics that look the same are reported to their owner; Nucifraga does not choose.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Ask for a dashboard that already exists | It is offered first | BLD-1.1 |
| 2 | The module's check reports an error after 5 rounds | No proposal; it shows what is missing | BLD-1.2 |
