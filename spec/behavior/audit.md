# Audit

## Purpose

State what is recorded and how any alteration of the record is noticed, even by whoever controls
the storage.

**Depends on:** `../architecture/storage.md`, `privacy.md`.

## AUD-1 What is recorded

- **AUD-1.1.** Each act: sign-ins, missions, plans, calls to modules, what was sent to models, proposals, approvals, mandates, changes and their outcome, refusals, configuration, brake, and who read the record.
- **AUD-1.2.** Each record says who, for whom, what, when, with which authority, the result, and the numbers that find it in the module (request and receipt).
- **AUD-1.3.** It holds no figure, text of the question, token or secret: their hashes and references.
- **AUD-1.4.** If it cannot be recorded, it is not done.
- **AUD-1.5.** **The form of a record** is `nucifraga.audit_record`: `act`, who (`by`), with which authority, the result, the code of a refusal or a failure, and `about`, whose members are only hashes, `kid`, numbers, instants, versions and paths of the storage. When, and in which replica, is said by the event that holds it. The list of acts is closed, and grows with each version, together with what they need: for whom, the person, and the numbers of the module. An act that changes something is recorded before, as `begun`, and after, as `done` or `failed`; the others, once.

  | Act | When | Result | `about` |
  |---|---|---|---|
  | `service.started` | The storage is open and the outside place was looked at, before `/readyz` answers 200 | `done` | `version`, `configuration`: the SHA-256 of the bytes of the file |
  | `service.refused` | It cannot start, once the storage is open | `refused`, with its code | The same |
  | `service.stopped` | An orderly stop, before its last seal | `done` | — |
  | `key.begun` | Before the first seal of a signing key | `done` | `key`; `key_before`, if there was one |
  | `storage_key.changed` | `keys change`: before the first key, and at the end | `begun`, then `done` or `failed` | `version` |
  | `restore.done` | `restore <source>`, in all its forms, inside what is put in place | `done` | `version`, `order` (`first`, `again` or `apart`), `backup`, `backup_at` |
  | `restore.undone` | `restore --undo`, inside what comes back | `done` | `version`, `order`: `undo` |
  | `restore.kept` | `restore --keep`: before the first renaming, and at the end | `begun`, then `done` or `failed` | `version` |
  | `stream.expired` | Before and after deleting a stream, or a pack of a chain, because of its age | `begun`, then `done` or `failed` | `path`, that of the stream or the pack; `number` and `hash` of its last event |
  | `damage.found` | Once for each item, in the check or in the comparison of FMT-4.3 | `done`, with the code of what was found | `path`; `number`, if it is of a record |
  | `damage.ended` | The same item is well again | `done` | `path` |
  | `clock.doubted`, `clock.agreed` | The clock stops being confirmed, and is again (FMT-3.7) | `done` | `since`: the instant of the last seal that agrees |
  | `copy.late` | The outside copy is late more than 15 minutes | `done`, with `NUC_AUD_NO_OUTSIDE_COPY` | `number`: the first seal that waited; `since`: its instant |
  | `copy.back` | It is up to date again | `done` | The same |

  `by` is `command` and `authority` `operator` in `storage_key.changed` and in those of `restore`; in the others, `service` and `configuration`. A `failed` has the code of the error; where the table does not name a code, it is `null`. What is written complies with this table; whoever verifies looks only at the schema.
- **AUD-1.6.** **What a command does is recorded by the command.** The chain of the service has only one writer, so each command that changes something opens a chain of its own, with a new replica (FMT-4.2), and the next seal of the service covers it. `keys change` and `restore --keep` write it in the storage; `restore`, in `restoring/`, and `restore --undo`, in `replaced/`, before `complete`: so the record arrives with what is put in place, whole or not at all. If one was cut and repeated there may be two that say the same. A command that is refused before changing anything records nothing. With `restore`, the next seal takes from that record what was ordered (FMT-4.8). `backup`, `verify-backup`, `check` and `audit verify` change nothing and record nothing; who read the record is recorded from 0.3, when somebody can be named. If a command cannot record, it does nothing, `NUC_AUD_CANNOT_RECORD`; if it is the `done` that fails, what was done stays, and the error says so. The service does the same: without its `service.started` it does not start.

## AUD-2 That nobody can alter it unnoticed

- **AUD-2.1.** Each record carries the hash of the previous one, by replica. The form of records, chains and seals is in FMT-4.
- **AUD-2.2.** Every minute with activity, and with each change, the chain is sealed with a signing key that is not in the storage. Each event of `authority`, and each cancellation or stop, is also sealed at once. A minute is counted from the first record that no seal covers; an orderly stop writes the last one, and waits for the outside place 5 seconds at most [Default]. **One seal covers all that waits:** what arrives while one is being written goes together in the next, so at most one is written at a time.
- **AUD-2.3.** Each seal is also copied outside: to the place `ornis` or the administrator gives. Without it, whoever controls the storage could cut the end of the record and nobody would notice; Nucifraga says so permanently to the administrator while there is no such place.
- **AUD-2.4.** A change is presented as finished only when its seal was written and copied outside. A change of **high** risk does not begin until the seal that covers its intent is outside. If the copy is late more than 15 minutes [Default], no change starts and the administrator is told: with `NUC_AUD_NO_OUTSIDE_COPY` in the log, then and each day while it lasts, and once more, with the interval, when it is up to date. **Without an outside place configured, a change of high risk does not begin either,** `NUC_AUD_NO_OUTSIDE_COPY`, until an administrator signs that the installation accepts it (ADM-1.2), which is told to every administrator; the notice of AUD-2.3 stays. Changes of low and medium risk go on. Withdrawals, cancellations and stops act from the first moment, but are shown as finished only when their seal is outside. Until then the screen says "In force here; not yet safe outside".
- **AUD-2.5.** `nucifraga audit verify [--key <kid>] --config <file>` checks it without the service, running or stopped, by FMT-4.11: hashes, order, seals and the copies outside. It names the first broken record. It is given the `kid` of a key accepted beforehand, with `--key <kid>`, as many times as keys, or takes that of `audit.signing_key` of its own configuration. It reaches the others only through seals of change, or through a change signed by an administrator (FMT-4.5), which it always names; for this it also needs `--first-administrator <fingerprint>`, that of the first link of `authority`, which the auditor keeps from outside. If it finds another first link (APR-4.18), it stops there with code 5 and names it; the option is repeated for each one that the auditor accepts. Without the option, it believes nothing signed after that change, says so and ends with code 5. It never believes a key only because it is in the storage, in a seal or in the outside place. If the outside place does not answer, it says the rest and ends with 6, or with 5 if something was found. `check` and `keys new` say the `kid` of the key, so that whoever audits can keep it from outside. **The separate program** (THR-7.6) is `nucifraga-verify --key <kid> [--storage <folder>] [--outside <folder>] [--language <es|en>] [--json]`, with one of the two folders at least. It reads no configuration, needs no secret, opens no connection and writes nothing: `--storage` admits a storage or a backup, and `--outside`, a directory, or what somebody downloaded from the object store. Its answer is a `nucifraga.report`, with the codes of exit of OPS-1.1, and gives the same findings as `audit verify`, in code, path and order.
- **AUD-2.6.** What was recorded after the last outside copy and then lost cannot be noticed; nor that somebody who writes in the storage added to it or changed it before its seal. That window is one minute; while the outside place does not answer, up to 15, with changes of low and medium risk included. For those of high risk there is none.

## AUD-3 Reading it

- **AUD-3.1.** Auditor: everything, without content. Administrator: what they need to operate. Each person: their own.
- **AUD-3.2.** Four ready questions: what changed and who allowed it; what left the company; what was refused; what was done by mandate.
- **AUD-3.3.** It is exported in an open format, with what is needed to verify it. The export carries in clear, for each approval, its envelope, the documents of its calls and its proof, which hold addresses, identifiers and hashes, and never the bodies. With it, the public keys and the outside seals, `verify-authority` checks everything without the installation key. Bodies are checked only where that key is; the report says which were not.

## Codes

`NUC_AUD_BROKEN`, `NUC_AUD_NO_OUTSIDE_COPY`, `NUC_AUD_CANNOT_RECORD`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Alter, delete or change the order of a record and compute every hash again | Noticed | AUD-2.2 |
| 2 | Cut the record back to an earlier seal | Noticed by the copy outside | AUD-2.3 |
| 3 | The record cannot be written | No change happens | AUD-1.4 |
| 5 | `keys change` cut in the middle | A chain with only `begun`; the one that ends it has another, with `done` | AUD-1.6 |
| 6 | A restore cut after each step | What there was, without a record of it; or what was restored, with it | AUD-1.6 |
| 4 | A change of high risk without an outside place, before and after an administrator accepts it | Refused; then it begins | AUD-2.4 |
