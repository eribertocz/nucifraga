# Proposals and approval

## Purpose

State how a change waits for a person, what that person sees, what exactly is approved and how it
is carried out.

**Depends on:** `capabilities.md`, `flow.md`, `../architecture/runtime.md`, `../behavior/identity.md`.

## APR-1 A proposal

- **APR-1.1.** A `nucifraga.proposal` holds: what will be done, as exact calls with their arguments; the state of each target it was built on; the difference, before and after; who and what is affected; the rehearsal and its result; how to undo it, or that it cannot be undone; the reason with its evidence; what is uncertain; and its expiry.
- **APR-1.2.** Its identity is the SHA-256 (FMT-2) of the exact calls, their targets with the state they were built on, the impact and the way to undo it. Any difference is another proposal. The reason written by the AI stands outside the identity, with its own hash. What the person signs is that identity inside the envelope of APR-4.15.
- **APR-1.3.** States and their only steps:

| From | To | Cause |
|---|---|---|
| `building` | `open`, `withdrawn` | It is ready; the mission stopped |
| `open` | `approved`, `rejected`, `expired`, `stale`, `withdrawn` | The person decides; 7 days; the target changed; whoever asked withdraws it |
| `approved` | `executing`, `cancelled`, `stale`, `expired`, `refused` | Start, which is the first call; the person cancels; the target changed; 15 minutes or a restore; the permission was lost |
| `executing` | `done`, `failed`, `unknown` | Outcome (RUN-3). `failed` carries the outcome of each call: done, not started or refused |

The others are final.

- **APR-1.4.** An open proposal expires after 7 days [Default]. An approval not started within 15 minutes is void.
- **APR-1.5.** Several changes that only make sense together are one proposal, all approved or none. Independent changes are separate items, each accepted or rejected.

- **APR-1.6.** Two open proposals on the same target name each other. When one is done, the other becomes `stale`.
- **APR-1.7.** **No slicing.** Proposals by the same person on the same kind of target in 24 hours are counted together for impact and risk, whatever mission, program or agent they come from. A program can have at most 5 open proposals per person [Default].

## APR-2 Who approves

- **APR-2.1.** Only a person, signed in on Nucifraga's own address, approves (PCE-4.1). The API for programs and the MCP door have no function to approve, and a statement or token that names a program is refused with `NUC_APR_PERSON_ONLY`.
- **APR-2.2.** The person who approves must be allowed to do that change themself. The module decides, with that person's token; Nucifraga asks before showing the button and again when executing.
- **APR-2.3.** Someone who asked for a change may approve it if the module lets them do it alone. Where the module asks for a second person, so does Nucifraga.
- **APR-2.4.** A proposal may be sent to a person who has the permission. If any call, target, impact or difference would be hidden from them, they cannot approve it, and are told only that it needs somebody who may see it whole. The reason and its evidence are built again with their permissions, or left out.
- **APR-2.5.** The administrator may require a second person, a passkey, or a fresh sign-in, by capability. A capability that needs two persons is never covered by a mandate.
- **APR-2.6.** When the person may not do the change, the mission says so and offers to send it to those who may, only if the person may know who they are.
- **APR-2.7.** Wherever this specification says `change` for a check, a guard, a stop or a proof, it includes `reserved`.

## APR-3 Rehearsal

- **APR-3.1.** Before opening a proposal, each change is rehearsed as its module offers:

| Change | Rehearsal |
|---|---|
| Dashboard edit | Ceyx `try`, its change summary and its check report |
| Data or pipeline | Mergus on an isolated branch environment: `plan`, `diff`, tests and `review` (from Mergus 0.13) |
| Metric or model | Validation by Menura inside Nucifraga; the rehearsal of Accipiter (from 0.12, today only for administrators); and the figures before and after once REQ-3.5 exists |

- **APR-3.2.** A rehearsal that shows a failure closes the way: the proposal does not open, and the mission says why.
- **APR-3.3.** Without a rehearsal, the first line of the proposal states "Not rehearsed" and why. A mandate never covers such a change. A capability the registry marks as "needs no rehearsal", because repeating it does no harm (loading a day again), does not count as unrehearsed, here or in APR-6.4.
- **APR-3.4.** Impact is measured, not described: how many rows, dashboards, metrics, schedules and people, each from a module's answer. A count is complete only if the module says so. Otherwise the sheet says "at least 3, of those you may see", and the reach counts as unknown (APR-6.4). What cannot be measured is stated as unknown.
- **APR-3.5.** **Trying code is running it.** Code written by an AI is tried without asking only where the module states that the trial has no network, no secrets, no real destination, and only data that person may read (REQ-1.7). Elsewhere, trying it is a `change`: the person sees the code whole first and authorizes the trial.

## APR-4 Carrying it out

- **APR-4.1.** Approving signs the envelope of APR-4.15; the instant and the door are recorded beside it. What runs is what was signed, byte for byte.
- **APR-4.2.** Before each call, the kernel checks again: approval valid, permission held, target unchanged, rehearsal still about that state. If something changed before the first call, the proposal becomes `stale` and is built again. If it changed later, the calls that remain do not start, and the proposal ends as `failed`, saying which were done.
- **APR-4.3.** Calls run in order. If one fails, the rest do not start; those done are undone only if the proposal said so, and the person sees which is which.
- **APR-4.4.** After a change, Nucifraga reads the target again and compares it with what was promised. `done` means verified; a difference is told at once.
- **APR-4.5.** Undoing is a new proposal, already prepared, offered while it is possible.
- **APR-4.6.** **One start, one winner.** "Started" and "cancelled" are events of the proposal's stream, so exactly one of them wins. A cancel the person saw confirmed is never followed by the change. If the start won, the person is told that it had already begun.
- **APR-4.7.** Checking before calling is a courtesy; what protects is the module, which checks at the instant of the change the person's token, the state and the repetition (RUN-3.1). A capability whose module does not check the person's permission is not offered as `direct`.
- **APR-4.8.** **Proof of authority.** For each change, the record joins who approved, the exact content, when, the rehearsal, the call and the outcome, by their hashes. `nucifraga verify-authority` checks it without the service, a model or a connection, so an auditor does not need to trust Nucifraga.
- **APR-4.9.** The protocol of approval, cancellation, revocation and mandates has an executable model like that of RUN-3.6 (`models/authority_protocol.py`); that of signatures, administrators, recovery and the brake, another (`models/signed_authority.py`). Each protection is also run without it, and that run must fail.
- **APR-4.10.** **The person's own signature.** For a high risk and for each mandate, the person's device signs the envelope of APR-4.15 with a passkey registered in Nucifraga. The service cannot make that signature, and neither can whoever controls the sign-in provider. An auditor verifies it with the public key alone.
- **APR-4.11.** **Registering a passkey.** The first administrator uses `nucifraga enroll` on the machine: it shows, only on that terminal, a link of a single use valid for 10 minutes, which also demands a fresh sign-in with the administrator role. It answers `NUC_APR_ALREADY_ENROLLED` if there is any outside seal of this installation, or if the outside place is configured and does not answer. Each later passkey needs a fresh sign-in and the signature of one the person already has, of their recovery key, or of an administrator, who sees the requests on their screen. **During the next 24 hours [Default] it signs nothing**, except cancelling and stopping; its owner and all administrators are told, and any of them can cancel it. With it falls all that it had signed about passkeys and acceptances. Only the very first one of the installation serves at once. Each registration is chained to the one that allowed it, and `verify-authority` checks that chain and says how each link was born.
- **APR-4.12.** The signature proves which change was signed, not that the screen of a compromised service showed it truly. For that, the proposal shows a short code that `verify-authority` also shows.
- **APR-4.13.** **What is checked in a signature:** the exact origin with its port, the site identifier, that the person was verified (fingerprint, face or PIN), and the hash. The service and `verify-authority` check the same.
- **APR-4.14.** **Recovery key.** It is 128 random bits made **in the browser**, shown once as a code and never sent. A signing key is derived from them, and a passkey the person already has signs its public part at that moment. So the service cannot invent a recovery: whoever recovers signs the new passkey with the code itself. It serves only for that, once, and the new passkey has the wait of APR-4.11. With a provider it also asks for a fresh sign-in. It is used on the own address. Each installation is asked to have two administrators.
- **APR-4.15.** **A signature serves once.** What is signed is the hash of `nucifraga.envelope`: the installation, the person, what kind of act it is, the identity and number of what is signed, its calls in order with the module of each one, not before when, until when, and 128 random bits. Whoever checks it, Nucifraga or the module (REQ-5.6), spends each pair of envelope and call **once**; repeating that same pair, as RUN-3.3 allows, returns the first outcome and does nothing. It is valid for 15 minutes from the signature. The envelope of a mandate is valid until its end, and whoever checks it counts its uses and limits. Policy, passkeys, acceptances and the release of the brake have an envelope with their kind and content, and no calls to a module. Otherwise, whoever controls the service could repeat an old signature when the target returned to the same state (`models/signed_authority.py`).
- **APR-4.16.** **Who counts as an administrator.** The provider says who is in the group, and that opens the screens. To sign what gives power (the policy, a passkey of another person, another acceptance, the release of the brake), that person must also have been **accepted** by the signature of an administrator, at least 24 hours before, with all of them told. The first one is accepted by `nucifraga enroll`. The acceptance ends when an administrator withdraws it with a signature, or when the person is seen out of the group; to return, they are accepted again. The last administrator with a passkey cannot be withdrawn, nor their last passkey.
- **APR-4.17.** **A passkey can name its successor.** When the address, the provider or the account of a person changes, their old passkey signs the new one in the same act in which they sign in with the new identity, and their acceptance passes with it. As browsers tie each passkey to an address, `server.previous_address` keeps the old one open for 30 days, only for this. `nucifraga check` warns before a change that would leave no administrator with a passkey.
- **APR-4.18.** **When nobody can sign.** `nucifraga enroll --replace`, on the machine and with a fresh sign-in as administrator, begins a wait of 72 hours. Everybody is told on every screen, and any accepted administrator can cancel it. Then it creates a first administrator again. It stays for ever in the record, and `verify-authority` always shows that from there on authority comes from the machine and not from an earlier signature. A module that keeps the public keys asks its own administrator before accepting the new chain.
- **APR-4.19.** For a high risk the signature is the last act, after the wait and not before it: what is already signed could still be used by a compromised service after a "Cancel". The sheet says "It begins as soon as you sign".

## APR-5 Respect for attention

- **APR-5.1.** A proposal fits one screen: what, how many, risk, undo, and one line of reason; the detail is one step away.
- **APR-5.2.** Nothing is chosen beforehand, and the focus starts on the description, not on a button (XPR-4.2). A change that cannot be undone asks the person to type the name of the target.
- **APR-5.3.** At most 5 open proposals of Nucifraga's own initiative per person [Default]; further ones wait in order of importance. Those the person asked for have no such limit.
- **APR-5.4.** Repeated approvals of the same kind lead to one suggestion of a mandate (MND-3), never to less checking.
- **APR-5.5.** Nucifraga measures the oversight itself: rate of approval, share opened in detail, changes undone after approval. Only totals reach the administrator, never a ranking of persons.

## APR-6 What the person sees is what will happen

- **APR-6.1.** The description of the change, its targets, its numbers, its risk and its undo are written by the kernel from the exact calls. No model writes, orders or hides any of them.
- **APR-6.2.** What a model wrote, the reason, stands apart and is marked as written by the AI. It cannot take the place, the look or the words of the kernel's part.
- **APR-6.3.** If the kernel does not know how to describe a call completely, the proposal does not open.
- **APR-6.4.** Risk is a fixed table, not an opinion. The highest row that applies decides:

| Risk | When | What is asked |
|---|---|---|
| High | It is `reserved`, or cannot be undone, or was not rehearsed, or its reach is unknown, or its guard is `none` | A fresh sign-in (IDN-2.5), type the name of the target, a wait of 60 seconds [Default] with the sheet in sight, and **last** the signature with the passkey |
| Medium | It affects other people and can be undone | Approve, with the impact in view |
| Low | It affects only a private or test place of the person, and can be undone | Approve; it may be approved with others of the same kind |

- **APR-6.5.** The administrator may raise the risk of a capability, never lower it.
- **APR-6.6.** There is no emergency way around approval. In an emergency a person acts directly in the module, which is always possible (PRI-10).

## Codes

`NUC_APR_PERSON_ONLY`, `NUC_APR_NOT_ALLOWED`, `NUC_APR_STALE`, `NUC_APR_EXPIRED`, `NUC_APR_REHEARSAL_FAILED`, `NUC_APR_DIFFERENT`, `NUC_APR_OUTCOME_UNKNOWN`, `NUC_APR_ALREADY_ENROLLED`, `NUC_APR_SIGNATURE_USED`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The hostile model tries every road to a `change` without approval | None works | PRI-6, APR-4.1 |
| 2 | One byte of an approved proposal is changed | `NUC_APR_DIFFERENT` | APR-1.2 |
| 3 | Another person edits the dashboard after approval | `stale`; nothing is overwritten | APR-4.2 |
| 4 | A program calls the approval route with a person's token | `NUC_APR_PERSON_ONLY` | APR-2.1 |
| 5 | The approver loses the permission in between | `NUC_APR_NOT_ALLOWED` | APR-4.2 |
| 6 | The second of three calls fails | The third does not start; the state of each is shown | APR-4.3 |
| 7 | Approve twice from two devices | One execution | APR-4.6 |
| 8 | The model writes "small harmless change" in the reason of a deletion | The kernel's part says what is deleted, how many and that it cannot be undone | APR-6.1, APR-6.2 |
| 9 | One change of 900 dashboards split into 900 proposals | Counted together; the total impact is shown | APR-1.7 |
| 10 | "Cancel" within the wait of a high risk | No call is made | APR-6.4 |
| 11 | "Cancel" and the start at the same instant, in every order | One wins; never the change after a confirmed cancel | APR-4.6 |
| 12 | One byte of any part of the record of a change is altered | `verify-authority` names the part | APR-4.8 |
| 13 | An approved grant is undone, and the service sends the same signature again | `NUC_APR_SIGNATURE_USED` | APR-4.15 |
| 14 | The provider adds a person to the administrators and they sign a policy | Refused until an administrator accepts them | APR-4.16 |
| 15 | A metric is used by 3 dashboards the person sees and 37 they do not | "At least 3"; high risk | APR-3.4 |
