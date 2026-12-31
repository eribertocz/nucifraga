# Tests

## Purpose

State how it is proved that Nucifraga does what this specification says.

**Depends on:** `standards.md`, `../mind/models.md`, `../security/threat-model.md`.

## TST-1 Two kinds of proof

- **TST-1.1.** **What must always hold** (kernel, authority, storage, figures) is proved with tests that pass or do not. One failure blocks.
- **TST-1.2.** **What an AI does** is measured with exams, with a number, its margin and a minimum. It is never presented as a guarantee.
- **TST-1.3.** No test of the first kind uses a real model: a programmed one takes its place, or a hostile one.

## TST-2 The layers

| Layer | What it proves |
|---|---|
| Unit | Each rule, with its identifier in the name |
| Properties | Thousands of invented cases: plans, labels, sums, canonical JSON |
| Executable models | Every order of calls, failures and pauses, within bounds (RUN-3.6, APR-4.9); loom for what is concurrent |
| Against the real code | The same sequences of the model are run in the code and must give the same |
| Malicious input | Random and constructed, for each reader of outside bytes |
| Contracts | Examples, invalid ones and, after 1.0, compatibility with the earlier versions of the same major version; each X.0.0 deletes those tests and begins again (DEL-6.2) |
| Neighbors | Doubles in each change; real releases each night (CNX-1.11) |
| Failures | Cut power, full disk, slow network, a wrong clock, storage that answers twice |
| Attacks | The whole of THR-3, with the hostile model |
| Screens | Every state in 4 themes, 2 languages, 3 sizes and 3 frames; keyboard; axe |
| Whole journeys | From question to verified change, in an installation made by `ornis` |
| Mutations | Errors are put into the kernel on purpose: the tests must notice |

- **TST-2.1.** Coverage of regions, which the stable compiler gives: 95 % in layers 0 to 4 and in what ARC-2.5 marks as trusted, 85 % in the rest [Default]. In the kernel, no mutation survives without a written reason.
- **TST-2.2.** A test that fails sometimes is a defect of the first order: it is corrected, never repeated until it passes.
- **TST-2.3.** Each defect found gains a test that fails without its correction.
- **TST-2.4.** **The load of the storage gates 0.2:** 400 days of invented streams in a directory, at the reference load (OPS-4.1) and at 10 times it, for start, seal, backup, restore and expiry. If a target of PRF-1, PRF-1.8 or OPS-3.2 fails at the reference load, with a backup and a restore on the disk of PRF-1.8, `storage.md` is opened again before anything is built on it; at 10 times, it is published; there the backup and the restore may be estimated from two smaller sizes, and it says so. **It is decided** on a computer that meets three conditions, whatever it is called: 4 processors, 8 GB given to the program, and a disk that flushes a small file in 0.6 ms or less (median), measured by the same bench just before and written beside the result. The machines of the sessions of development meet them (0.26 ms with its folder, on 2026-12-31), so anybody can repeat it. The same is tried on an object store with several replicas before those are offered.
- **TST-2.5.** **That of the missions gates 0.4:** 50 programmed missions at once, without a model, with the process stopped every minute, in turns by killing it and by an orderly stop (RUN-4.3), and started again, and also over a backup made while missions and watches begin and end and the day changes, with cuts while the feeds are built again, and 1 % of the answers of the storage lost after success. No effect twice, no mission lost, and the targets of PRF-1.

## TST-3 Exams of the mind

- **TST-3.1.** Six sets: understanding, investigation, languages (EXP-5), honesty (saying "I do not know"), advice (ADV-4.2) and signals (NTE-6.1, with known anomalies to count also those missed). Data is invented with a known truth; some cases have no cause to find.
- **TST-3.2.** A part of the tasks is secret for whoever writes prompts, and is changed every quarter.
- **TST-3.3.** A change of prompt, model or pack runs its exam before and after. It enters only if no set gets worse beyond its margin.
- **TST-3.4.** Real models are paid: each change runs a sample, the version runs everything, with a maximum of spending set by the maintainer.
- **TST-3.5.** An AI may help to grade the writing, never the figures, permissions or causes.
