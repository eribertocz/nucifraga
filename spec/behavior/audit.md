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

## AUD-2 That nobody can alter it unnoticed

- **AUD-2.1.** Each record carries the hash of the previous one, by replica. The form of records, chains and seals is in FMT-4.
- **AUD-2.2.** Every minute with activity, and with each change, the chain is sealed with a signing key that is not in the storage. Each event of `authority`, and each cancellation or stop, is also sealed at once. **One seal covers all that waits:** what arrives while one is being written goes together in the next, so at most one is written at a time.
- **AUD-2.3.** Each seal is also copied outside: to the place `ornis` or the administrator gives. Without it, whoever controls the storage could cut the end of the record and nobody would notice; Nucifraga says so permanently to the administrator while there is no such place.
- **AUD-2.4.** A change is presented as finished only when its seal was written and copied outside. A change of **high** risk does not begin until the seal that covers its intent is outside. If the copy is late more than 15 minutes [Default], no change starts and the administrator is told. **Without an outside place configured, a change of high risk does not begin either,** `NUC_AUD_NO_OUTSIDE_COPY`, until an administrator signs that the installation accepts it (ADM-1.2), which is told to every administrator; the notice of AUD-2.3 stays. Changes of low and medium risk go on. Withdrawals, cancellations and stops act from the first moment, but are shown as finished only when their seal is outside. Until then the screen says "In force here; not yet safe outside".
- **AUD-2.5.** `nucifraga audit verify` checks it without the service: hashes, order, seals and the copies outside. It names the first broken record. It is given the `kid` of a key accepted beforehand, with `--key <kid>`, or takes that of `audit.signing_key` of its own configuration. It reaches the others only through seals of change, or through a change signed by an administrator (FMT-4.5), which it always names; for this it also needs `--first-administrator <fingerprint>`, that of the first link of `authority`, which the auditor keeps from outside. If it finds another first link (APR-4.18), it stops there with code 5 and names it; the option is repeated for each one that the auditor accepts. Without the option, it stops at that change, says so and ends with code 5. It never believes a key only because it is in the storage, in a seal or in the outside place.
- **AUD-2.6.** What was recorded after the last outside copy and then lost cannot be noticed. That window is one minute; while the outside place does not answer, up to 15, with changes of low and medium risk included. For those of high risk there is none.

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
| 4 | A change of high risk without an outside place, before and after an administrator accepts it | Refused; then it begins | AUD-2.4 |
