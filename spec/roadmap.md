# Roadmap

## Purpose

State the order in which it is built, what each version gives and what it waits for.

**Depends on:** `requests.md`.

## RDM-1 Versions

| Version | Name | A person can | Waits for |
|---|---|---|---|
| 0.1 | Foundations | Install it, check it, back it up, restore it and withdraw it. Storage on disk, encryption, formats, delivery | — |
| 0.2 | Record | Verify the record with a separate program, also with its copy outside | — |
| 0.3 | Persons | Sign in, register a passkey, see their control; the brake | REQ-5.8, REQ-5.9, REQ-5.10; REQ-5.11, REQ-5.15 and REQ-5.17 to REQ-5.20 to be installed by `ornis` |
| 0.4 | Plan | Nothing new to see. Language, labels, envelope and limits pass every attack with a hostile AI | — |
| 0.5 | Authority | Nothing new to see. Proposals, signatures and mandates, against simulated modules. FMT-6 and its kit are published | — |
| 0.6 | Figures | Ask a precise question, without AI, and receive the figure with its proof | REQ-5.1 (its points 1 and 2) beside `ornis`; Accipiter 0.7 (2026-12-31, estimated by Accipiter), reading a real publication of Mergus (its decision 0126). It does not wait for REQ-2.9 (Menura 1.8): until then it adds nothing by itself. The mark of personal data comes with Accipiter 0.10; until then every text counts as personal |
| 0.7 | Models | Connect a model, examine it and see what left | On a server installed by `ornis`, REQ-5.21 |
| 0.8 | First answer | Ask with their own words, and open the page of a metric with what Accipiter knows | — |
| 0.9 | Investigation | Ask "why": where, compared with what is usual, and grades. Of the data it knows only the freshness, and says so | — |
| 0.10 | Projection | Ask "what will happen" and "what if" | — |
| 0.11 | Mergus | Know why a load failed, also with Mergus alone on one computer (IDN-5) | Mergus 0.10 (its local door); REQ-1.8 |
| 0.12 | Specialist | Receive SQL, Polars, TOML and YAML written and corrected, as a file to apply, with exams against the real modules | Mergus 0.13 (trial on a branch and review); REQ-1.7 to try without asking, on a server also REQ-1.1 and REQ-1.2 and, beside `ornis`, REQ-5.27 (its second point); until then EXP-4.5; REQ-1.14 to read the project |
| 0.13 | Dashboards | Have a dashboard prepared in Ceyx | Ceyx 0.15 (2027-02-22, estimated by Ceyx); REQ-4.12, REQ-4.25, REQ-5.22, REQ-5.27 (its second point) |
| 0.14 | Guest and first changes | Use it inside Ceyx; approve with one sheet what Ceyx already opens to a program, and have it done. Publishing a dashboard is finished in Ceyx until 0.20 (REQ-4.4) | Ceyx 0.17 (2027-03-04, estimated by Ceyx); REQ-4.6, REQ-4.7, REQ-4.1 |
| 0.15 | Memory | Record decisions with what is expected; own words; crafts | — |
| 0.16 | Watches | Receive notices of what matters, and see if a decision served | — |
| 0.17 | Advisor | Receive advice with what to do, and learn if it worked | — |
| 0.18 | Signals | See signals on the screens | REQ-4.11 (Ceyx 0.20, 2027-03-19, estimated), REQ-1.13 (Mergus 1.2), REQ-5.13; without them, only in its panel |
| 0.19 | Mandates | Leave routines allowed, with limits | 30 days of real use with changes, without a serious failure [Default]; REQ-5.27 to change while the person is away; for loads from afar, REQ-1.1 and REQ-1.2 (Mergus 1.1) and REQ-1.11 (Mergus 1.2) |
| 0.20 | Whole platform | Operate by conversation all that the modules let a person do, authorizing each act; the place "Platform" complete | Accipiter 0.12; REQ-3.6, REQ-3.10, REQ-4.4, REQ-4.15, REQ-1.6, REQ-1.12, REQ-5.7, REQ-5.12. Each module enters when it is ready |
| 0.21 | Open | Connect other agents; the thread of the platform complete | — |
| 0.22 | Hardening | Nothing new: review by whoever did not write it (THR-6.3), load, failures, accessibility | — |
| **1.0** | Stable | Trust contracts that do not change | Every gate, and reach of 100 % (CAP-3.4) |

- **RDM-1.1.** Each version is useful by itself and complete: with its tests, texts, errors and guide. Nothing is left "for later".
- **RDM-1.2.** The kernel comes before the AI, on purpose: first what limits, then what is limited.
- **RDM-1.3.** Until 0.14, no version makes a change in a module: only drafts and files that a person finishes. That includes Mergus on one computer and trying unreviewed code where APR-3.5 makes it a `change`.
- **RDM-1.4.** If a neighbor is late, the order changes; a check is not removed to arrive.
- **RDM-1.5.** Dates are set by the maintainer when 0.1 begins. Here there are only those that neighbors publish, as "not before". `ornis` can install it from its 0.3.0, without a date yet; until then it is installed by hand.
- **RDM-1.6.** After 1.0: ontology (ONT), documents of the company, voice, several replicas over an object store (ARC-3.2), and simulations with official definitions (REQ-2.4).
- **RDM-1.7.** **One version, five days at most,** counted from the approval of its plan, as in the other modules. Four are to build and one of freeze, where only fixes enter. If it ends before, the later ones move forward, never before what they need of a neighbor. What does not fit is divided before beginning, never during. **The date gives way, and never a check:** a version with a rule without its test, or with a grave finding open, is not released on the fifth day; the author tells the maintainer as soon as it is seen, with what is missing and a proposed date. Inside Mergus alone it is shown from its version 1.2.
- **RDM-1.8.** **What 1.0 does not control.** Reach of 100 % depends on what the other modules open. If they are ready later, 1.0 waits for them, unless the maintainer accepts in writing the functions that stay as `handoff` or `guide` (CAP-3.4).

- **RDM-1.9.** **Milestones.** They only group versions, to say where the work is; what is published is always a version:

| Milestone | Versions | When it is reached |
|---|---|---|
| 1. Safe foundations | 0.1 to 0.5 | It is installed, persons enter, and everything is recorded and signed |
| 2. It answers | 0.6 to 0.10 | It gives figures with their proof, investigates causes and projects |
| 3. Specialist | 0.11 to 0.13 | It helps with Mergus, writes in each language and prepares dashboards |
| 4. It lives in the platform | 0.14 to 0.18 | Inside Ceyx, it makes changes with a signature, remembers, watches, advises and signals |
| 5. It does all | 0.19 to 0.21 | Allowed routines, parity with every module, and other agents |
| 6. Ready | 0.22 and 1.0 | Reviewed by whoever did not write it, and stable |

- **RDM-1.10.** **What each module has to have, and for what.** The dates are those that each one estimates, read on 2026-12-23; the table is read again on planning each version:

| Module | Version | Estimated | For | If it is late |
|---|---|---|---|---|
| Accipiter | 0.7 | 2026-12-31 | 0.6 | 0.6 waits |
| Accipiter | 0.10 | 2027-01-15 | The mark of personal data, from 0.6 | Every text counts as personal |
| Accipiter | 0.12 | 2027-01-25 | 0.20 | Its administration is prepared, and the person finishes it |
| Mergus | 0.11 | 2027-01-05 | 0.11 | With 0.10, only what its local door gives |
| Mergus | 0.13 | 2027-01-15 | 0.12 | 0.12 waits |
| Mergus | 1.1, 1.2 | None yet | 0.18 on its screens; 0.19 from another machine | Only in our panel; the command is shown |
| Mergus | 1.4 | None yet | 0.20 | Its administration is a guide |
| Ceyx | 0.3.0 | Released | 0.3, only its document `ceyx.design_tokens`, which is copied (PCE-1.6) | Nothing: it is published |
| Ceyx | 0.15 | 2027-02-22 | 0.13 | 0.13 waits |
| Ceyx | 0.17 | 2027-03-04 | 0.14 | 0.14 waits |
| Ceyx | 0.20 | 2027-03-19 | 0.18 on its screens | Only in our panel |
| Ceyx | 0.21 | 2027-03-24 | 0.20 | What it does not open is finished by the person |
| Menura | 1.8 | 2027-03-31 | Whether a metric adds (`additivity`), subtotals in standard SQL (ACC-1.11) and whether higher is better (`desired_direction`), from 0.6; all three specified on 2026-12-23 | It asks again for each total, and does not say better or worse |
| Menura | 1.9 to 1.11 | 2027-04-30 on | Quality of 0.9 and 0.17 | It works without it |
| Ornis | C6 1.2 | Specified on 2026-12-23; its checker comes with its 0.4 (2027-01-04). Until then the release sheet declares 1.1 | 0.3 | Installed by hand |
| Ornis | One not numbered, with Nucifraga inside | None yet | Being installed by `ornis`, from 0.3; an outside model on a server with containers, 0.7: `ornis` first has to prove a way out only to that address (NET-5.8) | Installed by hand; on such a server, a model inside |
| Ornis | The one with REQ-5.1, not numbered | None yet | 0.6 | 0.6 is tried with another provider, and beside `ornis` it waits |
| Ornis | 0.6 | 2027-03-05 | 0.13 and 0.14 with the permission in Ceyx given by itself | The administrator gives it by hand |
| Ornis | 1.1 | None yet | 0.18 and 0.20 | Without its signals and its thread |
- **RDM-1.11.** **A real model is tried before the plan of 0.4 is approved,** because until 0.7 everything else is tried with programmed ones, and the language of plans has to be one that a real one can write. It is a short trial, the last issue of the plan of 0.3, with invented data and code that is thrown away. It runs only as a job of the CI begun by hand, with a key and a maximum that the maintainer puts for it, in an environment that only they release, and takes away afterwards (FLU-8.5). The job enters with one change, is run, and another change removes it with its code and brings the figures: 60 questions, half in each language, with some that have no answer. It counts how many plans are valid the first time, how many after reading their error once (PLA-3), how many are the right one, the time and the cost. With fewer than 8 of each 10 right after one correction [Default], the language of plans is changed and tried again before building it. The author of the specification writes the figures in `decisions/`. It costs money: the maintainer authorizes the models and a maximum before each trial, and nobody else.

## RDM-2 Gates of every version

1. Each rule of the version has its test.
2. No attack of THR-3 works.
3. The exams pass their minimum, and the result is published.
4. The checker of C6 finds nothing.
5. The measures of PRF are published, also those not reached.
6. A person who did not take part completes the main journey with the guide only.
7. The maintainer approves.

## RDM-3 Which rules enter each version

- **RDM-3.1.** Each rule enters in exactly one version and never leaves it. `coverage/assignment.json` says which, and `tools/coverage.py` writes from it `coverage/<version>.md`. The CI fails if a rule is in no version or in two, if a list is not up to date, or if a rule of a released version has no test. A rule that needs something of a later version waits, in that part, for it.
- **RDM-3.2.** **The plan of a version** is `plans/<version>.md`: what enters and what does not, its schemas, a test for each rule that has none, and its issues by area (FLU-1.6). It is written and approved before its first line of code. It lists also the rules of which only a part enters, with what waits and for which version.
- **RDM-3.3.** Outside the lists are: VIS, PRI and CNV, which are fulfilled through other rules; THR-1, THR-2, THR-3, THR-5, THR-6 and THR-8, which are proved in every version; FLU, except FLU-1 and FLU-3, which is how we work from the first day; RDM and REQ; and, after 1.0, ONT, ARC-3.7, STO-1.3, PRF-1.9 and OPS-4.2.
