# Continuous integration and work flow

## Purpose

State what a change passes through, from the issue to the release.

**Depends on:** `testing.md`, `../delivery.md`.

## CIN-1 Checks

| When | What | Time |
|---|---|---|
| Each change | Format, warnings as errors, order of crates, unit, properties, contracts, models, attacks without real AI, screens, advisories, licenses, rules with a test | 10 minutes [Target] |
| Each night | Five platforms, long malicious input, mutations, real neighbors, failures, load | — |
| Each version | Everything, complete exams, attack with an adaptive model, upgrade from the previous one, second build that must match | — |

- **CIN-1.1.** The same checks run on the computer of whoever develops, with one command: `cargo xtask check`.
- **CIN-1.2.** The CI has the least permissions, actions fixed by hash, and no secret in changes that come from outside.
- **CIN-1.3.** The release is signed by the identity of the workflow, without keys kept by people.

## FLU-1 Work

- **FLU-1.1.** Everything begins in an issue with its rules, its files and how it will be known that it is ready. One change does one thing.
- **FLU-1.2.** What changes the behavior changes the specification first, and the maintainer approves it.
- **FLU-1.3.** Nobody approves their own change. What touches the kernel, authority, identity or cryptography has two reviews, one looking only for how to break it.
- **FLU-1.4.** The main branch is always ready to release.
- **FLU-1.5.** Versions follow semantic versioning. The list of changes is written for whoever uses it.
