# Proposals and approval

## Purpose

State how a change waits for a person, what that person sees, what exactly is approved and how it
is carried out.

**Depends on:** `capabilities.md`, `flow.md`, `../architecture/runtime.md`, `../behavior/identity.md`.

## APR-1 A proposal

- **APR-1.1.** A `nucifraga.proposal` holds: what will be done, as exact calls with their arguments; the state of each target it was built on; the difference, before and after; who and what is affected; the rehearsal and its result; how to undo it, or that it cannot be undone; the reason with its evidence; what is uncertain; and its expiry.
- **APR-1.2.** Its identity is the SHA-256 (FMT-2) of the exact calls, their targets with the state they were built on, the impact and the way to undo it. Any difference is another proposal. The reason written by the AI stands outside the identity, with its own hash. What the person signs is that identity inside the envelope of APR-4.15. The impact inside the identity is the one measured with the permissions of whoever asked. Each person who decides sees beside it what they themselves can count; it stays outside the identity, and the higher risk of the two applies.
- **APR-1.3.** States and their only steps:

| From | To | Cause |
|---|---|---|
| `building` | `open`, `withdrawn` | It is ready; the mission stopped |
| `open` | `approved`, `waiting_second`, `handed`, `rejected`, `expired`, `stale`, `withdrawn` | The person decides; two are needed and one signed; it was opened in its module (CNX-1.9); 7 days; the target changed; whoever asked withdraws it, or its mission is stopped |
| `waiting_second` | `approved`, `open`, `rejected`, `expired`, `stale`, `withdrawn` | The other person decides (APR-2.8); the consent of the first is void; as in `open` |
| `handed` | `done`, `failed`, `expired`, `withdrawn` | Read again: it is as prepared; it is another thing; 7 days without being done; as in `open` |
| `approved` | `open`, `executing`, `cancelled`, `stale`, `expired`, `refused` | The consent of the first is void before the first call (APR-2.8); start, which is the event of intent of the first call (RUN-3.2), also if that call still waits for its seal (AUD-2.4); the person cancels; the target changed; 15 minutes, a restore or the fall of the passkey that signed it (APR-4.21); the permission was lost |
| `executing` | `done`, `failed`, `unknown` | Outcome (RUN-3). `failed` carries the outcome of each call: done, done with a difference (APR-4.4), not started or refused |
| `unknown` | `done`, `failed` | A later reading of the module proves it, or a person who may do that change says what they saw (`POST /v1/proposals/{id}/outcome`); the record says which of the two. It is `done` only if every call was done and read again; if any had not started, it is `failed` and that call never starts |

The brake pauses an act without changing its state (RUN-6.1, RUN-6.2). The others are final.

- **APR-1.4.** An open proposal expires after 7 days [Default]. An approval not started within 15 minutes is void.
- **APR-1.5.** Several changes that only make sense together are one proposal, all approved or none. Independent changes are separate items, each accepted or rejected. The calls of one proposal are fixed whole when it is signed. None may use a value that only another call of the same proposal returns, and no two may change the same target: a `propose` that does so is refused with `NUC_PLA_FORM`. If a module needs both steps, it offers them as one call, or they are two proposals, the second prepared when the first is `done`. A proposal has at most 50 calls; more are divided into sheets (CAP-4.7), and beyond that it answers `NUC_PLA_LIMIT`.

- **APR-1.6.** Two open proposals on the same target name each other. When one is done, the other becomes `stale`.
- **APR-1.7.** **No slicing.** Proposals by the same person on the same kind of target in 24 hours are counted together for impact and risk, whatever mission, program or agent they come from. A program can have at most 5 open proposals per person [Default]; the next answers `NUC_LIM_PROPOSALS`. What counts is what was approved, begun or done in the last 24 hours, plus what is being decided.
- **APR-1.8.** While a proposal on a target is `unknown`, no other of the same capability on that target is approved, nor used by a mandate, until its outcome is known (APR-1.3). The sheet opens the place to look at.
- **APR-1.9.** **What was prepared and not used is tidied.** When a proposal is rejected or expires, the draft or branch that Nucifraga made for it in a module is offered to be deleted. After 30 days without an answer [Default] it is reminded once, with the others. It never deletes something a person has touched since.
- **APR-1.10.** **An `unknown` is not forgotten.** It stays in "For you" of whoever approved it, with the place to look at. They are reminded after one day and then each week, and after a week the administrators too, until it is `done` or `failed` [Default]. These reminders are not held back by WCH-2.3.

## APR-2 Who approves

- **APR-2.1.** Only a person, signed in on Nucifraga's own address, approves (PCE-4.1). The API for programs and the MCP door have no function to approve, and a statement or token that names a program is refused with `NUC_APR_PERSON_ONLY`.
- **APR-2.2.** The person who approves must be allowed to do that change themself. The module decides, with that person's token; Nucifraga asks before showing the button and again when executing.
- **APR-2.3.** Someone who asked for a change may approve it if the module lets them do it alone. Where the module asks for a second person, so does Nucifraga.
- **APR-2.4.** A proposal may be sent to a person who has the permission. If any call, target, impact or difference would be hidden from them, they cannot approve it, and are told only that it needs somebody who may see it whole. The reason and its evidence are built again with their permissions, or left out.
- **APR-2.5.** The administrator may require a second person, a passkey, or a fresh sign-in, by capability. A capability that needs two persons is never covered by a mandate.
- **APR-2.6.** When the person may not do the change, the mission says so and offers to send it to those who may, only if the person may know who they are.
- **APR-2.7.** Wherever this specification says `change` for a check, a guard, a stop or a proof, it includes `reserved`.
- **APR-2.8.** **Two persons.** When policy asks for a second person, for a change or for what reduces protection (ADM-1.3), the first one signs an envelope of consent, which names the act and has no calls: it cannot execute anything, and lasts as long as the proposal. The first one chooses to whom it is sent (APR-2.4); the proposal stays in `waiting_second`, in the "For you" of those, who may open it. Both must be different persons, counting joined accounts as one. That one signs the envelope that executes, which names the hash of the first, and it is done with their token. If only two administrators exist and one is missing, the change waits: that is what was asked. Before the first call it is checked again that the first one could still do the change and is not cut, removed or, for what an administrator signs, without acceptance; otherwise the consent is void and it returns to `open`.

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
- **APR-3.5.** **Trying code is running it.** Code written by an AI is tried without asking only where the module states that the trial has no network, no secrets, no real destination, and only data that person may read, and has a permission for it that changes nothing (REQ-1.7). Elsewhere, trying it is a `change`: the person sees the code whole first and authorizes the trial.

## APR-4 Carrying it out

- **APR-4.1.** Approving signs the envelope of APR-4.15; the instant and the door are recorded beside it. What runs is what was signed, byte for byte.
- **APR-4.2.** Before each call, the kernel checks again: approval valid, permission held, target unchanged, rehearsal still about that state. If something changed before the first call, the proposal becomes `stale` and is built again. If it changed later, the calls that remain do not start, and the proposal ends as `failed`, saying which were done. With the brake on it only waits, and its state does not change (RUN-6.1, RUN-6.2). "Target unchanged" is asked of the target of the call that is about to start.
- **APR-4.3.** Calls run in order. If one fails, the rest do not start; those done are undone only if the proposal said so, and the person sees which is which.
- **APR-4.4.** After a change, Nucifraga reads the target again and compares it with what was promised. `done` means verified; a difference is told at once.
- **APR-4.5.** Undoing is a new proposal, already prepared, offered while it is possible.
- **APR-4.6.** **One start, one winner.** "Started" and "cancelled" are events of the proposal's stream, so exactly one of them wins. A cancel the person saw confirmed is never followed by the change. If the start won, the person is told that it had already begun.
- **APR-4.7.** Checking before calling is a courtesy; what protects is the module, which checks at the instant of the change the person's token, the state and the repetition (RUN-3.1). A capability whose module does not check the person's permission is not offered as `direct`.
- **APR-4.8.** **Proof of authority.** For each change, the record joins who approved, the exact content, when, the rehearsal, the call and the outcome, by their hashes. `nucifraga verify-authority` checks it without the service, a model or a connection, so an auditor does not need to trust Nucifraga.
- **APR-4.9.** The protocol of approval, cancellation, revocation and mandates has an executable model like that of RUN-3.6 (`models/authority_protocol.py`); that of signatures, administrators, recovery and the brake, another (`models/signed_authority.py`). Each protection is also run without it, and that run must fail.
- **APR-4.10.** **The person's own signature.** For a high risk, for each mandate and wherever the module demands the proof (FMT-6.7), the person's device signs the envelope of APR-4.15 with a passkey registered in Nucifraga. The service cannot make that signature, and neither can whoever controls the sign-in provider. An auditor verifies it with the public key alone.
- **APR-4.11.** **Registering a passkey.** The first administrator uses `nucifraga enroll` on the machine: it shows, only on that terminal, a link of a single use valid for 10 minutes, which also demands a fresh sign-in with the administrator role. With `--link` it prints only that link, which begins with the public address and has its secret in the fragment, for `ornis` to show it. It answers `NUC_APR_ALREADY_ENROLLED` if a passkey ever existed, by `authority` or by the last outside seal (FMT-4.3), or if the outside place is configured and does not answer. Each later passkey needs a fresh sign-in and the signature of one the person already has, of their recovery key, or of an administrator, who sees the requests on their screen. When another device or person signs, both screens show the short code of APR-4.12 and it is compared. **During the next 24 hours [Default] it signs nothing**, except cancelling and stopping; its owner and all administrators are told, and any of them can cancel it. If it is cancelled in those 24 hours, nothing else falls, because it signed nothing. If a passkey is withdrawn later as stolen, whoever withdraws it says **since when**: from that instant falls what APR-4.21 says; what is earlier stays, and is shown so that it can be withdrawn one by one. A passkey withdrawn as stolen cannot cancel anything, not even APR-4.18. Only the very first one of the installation, and that of APR-4.18, which already waited 72 hours, serve at once. Each registration is chained to the one that allowed it, and `verify-authority` checks that chain and says how each link was born. `verify-authority` counts the 24 hours from the instant of the first outside seal that names the registration; without an outside place, from the first seal, and says so.
- **APR-4.12.** The signature proves which change was signed, not that the screen of a compromised service showed it truly. For that, the proposal shows a short code that `verify-authority` also shows.
- **APR-4.13.** **What is checked in a signature:** the exact origin with its port, the site identifier, that the person was verified (fingerprint, face or PIN), and the hash. The service and `verify-authority` check the same.
- **APR-4.14.** **Recovery key.** It is 128 random bits made **in the browser**, shown once as a code and never sent. A signing key is derived from them, and a passkey the person already has signs its public part at that moment. So the service cannot invent a recovery: whoever recovers signs the envelope of the new passkey with the code itself. It serves only for that, once, and the new passkey has the wait of APR-4.11. With a provider it also asks for a fresh sign-in. It is used on the own address. Each installation is asked to have two administrators.
- **APR-4.15.** **A signature serves once.** What is signed is the hash of `nucifraga.envelope`: the installation, the person, what kind of act it is, the identity and number of what is signed, the hash of each of its calls in order (FMT-6.2), and 128 random bits. Whoever checks it, Nucifraga or the module (FMT-6), spends each pair of envelope and call **once**; repeating that same pair, as RUN-3.3 allows, returns the first outcome and does nothing, also after its end. The first call is valid for 15 minutes from the signature; each later one, for that and the time the earlier ones are expected to take, 24 hours at most, which the sheet says. The envelope of a mandate is valid until its end, and whoever checks it counts its uses and limits. Resuming a mandate, policy, passkeys, acceptances, the release of the brake, a damage, a restore, a configuration, the removal, the cut and the return of a person, objecting to being removed, withdrawals, confirming the clock, releasing a quarantine, forgetting a value, keeping because of a claim, and leaving (DEL-5.2) have an envelope with their kind and content, and no calls to a module. Otherwise, whoever controls the service could repeat an old signature when the target returned to the same state (`models/signed_authority.py`). The envelope of forgetting a value never holds the value: it holds the SHA-256 of 32 random bytes and the value. The random bytes are only in memory and are lost when the act ends; if it is cut, it is asked again.
- **APR-4.16.** **Who counts as an administrator.** The provider says who is in the group, and that opens the screens. To sign what gives power (the policy, a passkey of another person, another acceptance, the release of the brake), that person must also have been **accepted** by the signature of an administrator, at least 24 hours before, with all of them told. The first one is accepted by `nucifraga enroll`. The acceptance ends when an administrator withdraws it with a signature, when the person is seen out of the group, or when they are cut or removed (IDN-4.6); to return, they are accepted again. After 30 days [Default] without the provider confirming that they are in the group, it only sleeps until they sign in with that role. Ending a session does not touch it. If the last one is seen out of the group, the acceptance sleeps and does not end, and the service says so to everybody. In the mode `local` none of this applies: there is one person. The last administrator with a passkey cannot be withdrawn, nor their last passkey. The first one does not wait those 24 hours, as its passkey does not (APR-4.11).
- **APR-4.17.** **A passkey can name its successor.** When the address, the provider or the account of a person changes, their old passkey signs the new one in the same act in which they sign in with the new identity, and their acceptance passes with it. As browsers tie each passkey to an address, `server.previous_address` keeps the old one open for 30 days, only for this; from the mode `local`, it is the one of IDN-5.8, only on that computer. `nucifraga check --connections` warns before a change that would leave no administrator with a passkey.
- **APR-4.18.** **When nobody can sign.** `nucifraga enroll --replace`, on the machine and with a fresh sign-in as administrator, begins a wait of 72 hours. In the mode `local`, where signing in needs the lost passkey, the link shown on the terminal takes its place. Everybody is told on every screen, and on the page of entry when it is not open to persons. Whoever was an accepted administrator when it began, also if their acceptance was asleep, can cancel it with their passkey alone until it ends, whatever the provider says of them. Then it creates a first administrator again. After a restore without the outside place, an administrator withdrawn since the backup can also cancel it; the way out is then to recover that place. It stays for ever in the record, and `verify-authority` always shows that from there on authority comes from the machine and not from an earlier signature. A module that keeps the public keys asks its own administrator before accepting the new chain.
- **APR-4.19.** For a high risk the signature is the last act, after the wait and not before it: what is already signed could still be used by a compromised service after a "Cancel". The sheet says "It begins as soon as you sign". The order is: fresh sign-in and scope to change, in one visit to the provider; the sheet; the name of the target; the wait; the signature. If the signature does not come within 15 minutes, that permission is destroyed.
- **APR-4.20.** **A half is never the end.** When a proposal ends as `failed` with something done, two new proposals are prepared at once: finish what is missing, and undo what was done, each only if it is possible. If neither is, the sheet says which state it is in and who can solve it. It stays first in "For you" until the person chooses or says that they leave it so.
- **APR-4.21.** **What falls with a stolen passkey,** from the instant that is said: all that it had signed that gives power (passkeys, recovery keys, successors, acceptances, policy, programs, connections, configurations, mandates and their resuming, returns after a cut, consents, and approvals that have not started) and what those signed in turn. The withdrawals it signed stay, so nothing comes back to life. The instant cannot be earlier than the last link on which the authority of whoever withdraws rests, and a withdrawal never makes itself fall. If nobody could administer afterwards, `NUC_APR_LAST_ADMINISTRATOR`. The withdrawal lists what fell in `authority`; whoever checks the chain calculates the same list, in the order of the stream. **What follows from it in other streams** is written as the brake writes its pause (RUN-6.4): the next event of each one says the fall, so either the fall or the next step wins, never both, although a replica was asleep. A mandate granted with that signature becomes `ended`; a resuming signed with it returns the mandate to `paused`; an approval not started becomes `expired`; an act that had begun makes no further call: the one already sent ends as RUN-3.3 and RUN-3.4 say. While its result is not known the proposal is `unknown`, and once it is, it is `failed` if there were calls left to start, with the outcome of each one (APR-4.2); a consent is void, and the proposal returns to `open`. Only then is the withdrawal shown as "in force", with the list of what had already begun. Besides, before a start, a call or a use of a mandate, `authority` is read from the storage, and a signature of a fallen key is void although its stream does not say it yet. A module does the same with the chain when it checks an envelope (FMT-6).
- **APR-4.22.** **An envelope without calls** counts as one pair and is spent once, by the event that it causes, in `authority` or in the stream of the mandate or proposal that it names; that event carries its hash. It must cause it within 15 minutes of the signature; what it grants lasts as its own rule says. It names the number and hash of the last event of that stream that the person was shown; if there is a later one of the same kind, it is refused with `NUC_APR_STALE`. Only the consent of APR-2.8 may wait longer: as long as its proposal, whose identity it names.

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
- **APR-6.4.** Risk is a fixed table, not an opinion. Where the module demands the proof (FMT-6.7), it is signed with the passkey in every row. The highest row that applies decides:

| Risk | When | What is asked |
|---|---|---|
| High | It is `reserved`, or cannot be undone, or was not rehearsed, or its reach is unknown, or it reaches more than 50 targets or persons, counted as APR-1.7 says [Default], or its guard is `none`, or the registry marks it so (CAP-2.2) | A fresh sign-in (IDN-2.5), type the name of the target, a wait of 60 seconds [Default] with the sheet in sight, and **last** the signature with the passkey |
| Medium | It affects other people and can be undone | Approve, with the impact in view |
| Low | It affects only a private or test place of the person, and can be undone | Approve; it may be approved with others of the same kind |

- **APR-6.5.** The administrator may raise the risk of a capability, never lower it.
- **APR-6.6.** There is no emergency way around approval. In an emergency a person acts directly in the module, which is always possible (PRI-10).

## Codes

`NUC_APR_PERSON_ONLY`, `NUC_APR_NOT_ALLOWED`, `NUC_APR_STALE`, `NUC_APR_EXPIRED`, `NUC_APR_REHEARSAL_FAILED`, `NUC_APR_DIFFERENT`, `NUC_APR_OUTCOME_UNKNOWN`, `NUC_APR_ALREADY_ENROLLED`, `NUC_APR_SIGNATURE_USED`, `NUC_APR_ADMIN_NOT_ACCEPTED`, `NUC_APR_PASSKEY_WAITING`, `NUC_APR_LAST_ADMINISTRATOR`.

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
| 13 | An approved grant is undone, and the service sends the same signature again | The first outcome is returned; nothing is done. After its end, for a call never made: `NUC_APR_SIGNATURE_USED` | APR-4.15 |
| 14 | The provider adds a person to the administrators and they sign a policy | Refused until an administrator accepts them | APR-4.16 |
| 15 | A metric is used by 3 dashboards the person sees and 37 they do not | "At least 3"; high risk | APR-3.4 |
| 16 | `enroll` for the first time, with sign-ins already sealed outside | It works: no passkey ever existed | APR-4.11 |
| 17 | `enroll --replace`, and the provider takes the administrator out of the group | They can still cancel it | APR-4.18 |
| 18 | An act of two calls whose first lasts 40 minutes | Both are done with one signature | APR-4.15 |
| 19 | The only person of a `local` installation loses passkey and code | They enter again after 72 hours | APR-4.18 |
| 20 | An act that demands two persons; the second signs the next day | It starts after the second signature, with the permission of the second | APR-2.8 |
| 21 | A proposal stays `unknown` for a week | Whoever approved it was reminded, and the administrators are told | APR-1.10 |
