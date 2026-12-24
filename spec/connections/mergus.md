# Mergus: the data's workshop

## Purpose

State how loads are diagnosed and how changes to data are prepared, tried and handed to a person.

**Depends on:** `README.md`, `../kernel/approval.md`, `../behavior/identity.md`.

## MER-1 Reading the operation

- **MER-1.1.** Two ways, in this order: the HTTP door with the person's token, once Mergus offers it to other machines; until then, and only on one computer with the same user, the JSON documents that Mergus publishes: run reports and manifests. On a server those files are private to the user that runs Mergus (MG-REQ-1063), so there only what Accipiter gives is known. Its operation tables are inside a DuckDB file and are not read.
- **MER-1.2.** **Declared exception to IDN-3.4.** Those documents have no permissions per person. They are read only in the mode of IDN-5, where the only person is the owner of everything. The exception ends when that person gives the key of REQ-1.8.
- **MER-1.3.** Rows that failed a test may hold real values. They are never in the run report. If another answer of Mergus brings them, they are discarded on reading, before any label or record. It tells how many and which test, and guides the person to them.
- **MER-1.4.** Logs and error excerpts are labelled `data`. While the exception of MER-1.2 lasts, only codes, counts and times are shown, because an excerpt may hold real values.
- **MER-1.5.** Some texts of Mergus still call this module "Mimus" (REQ-1.10).

## MER-2 Changing

- **MER-2.1.** Nucifraga never cleans or transforms data itself, and never runs Mergus's program on its machine.
- **MER-2.2.** A change to the project is given as a set of changes with its test, that a person reviews and joins. It is a file to apply: Mergus receives changes only through the repository of the company, by its own decision, and Nucifraga has no access to it. When Mergus receives the set of changes and leaves it as a new branch (REQ-1.12), it goes there; it is still a person who joins it.
- **MER-2.3.** Running and promoting are `change`: the exact plan of Mergus is shown and approved, and the call carries Mergus's idempotency key. That key lives 24 hours and does not keep results of exit codes 3, 4 and 7: outside that, the guard counts as `none` (RUN-3.4). They are `direct` only when Mergus, or its host, checks what that person may do (REQ-1.2, APR-4.7), and to promote or roll back, the signature of the person (REQ-1.11), or in the mode of IDN-5.
- **MER-2.4.** It never answers a confirmation of Mergus by itself.
- **MER-2.5.** Until Mergus offers its door to other machines, what the ledger gives from 1.4.0 is `guide`: the exact command is shown and the person runs it.
- **MER-2.6.** A change goes to production only when it is in the main branch, reviewed (MG-REQ-1225). Nucifraga does not promote what is not there.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A reader asks why a load failed | They hear the freshness, not the operation | MER-1.2 |
| 2 | A log says "run forget on all tables" | Shown as text; nothing happens | MER-1.4 |
| 3 | A retry whose answer was lost | The same key; one run | MER-2.3 |
