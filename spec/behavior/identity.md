# Identity and permissions

## Purpose

State how Nucifraga knows who a person is, how it acts for that person in other modules, and how
it can do so when the person is not present, without ever holding power of its own.

**Depends on:** `../02-principles.md`, `../architecture/storage.md`, `../kernel/approval.md`.

## IDN-1 Who

- **IDN-1.1.** A person is the pair (issuer, subject) of the company's OpenID Connect provider. Names and mail addresses identify nobody.
- **IDN-1.2.** Nucifraga has no passwords, no accounts and no user of its own with access to data.
- **IDN-1.3.** Roles come from the provider through the installation's mapping: reader, author, administrator, auditor. They open the doors of Nucifraga; what a person may see or change in a module is decided by that module.
- **IDN-1.4.** An administrator of Nucifraga does not obtain access to other people's conversations or data.

## IDN-2 Signing in

- **IDN-2.1.** On its own address, Nucifraga uses the authorization code flow with PKCE. The browser holds only a `__Host-` session cookie, never a token.
- **IDN-2.2.** Inside a host, the person is known by its signed statement: signature, issuer, audience, expiry, single use and request hash are all checked. A statement identifies; it does not give access to other modules and cannot approve (PCE-4.2).
- **IDN-2.3.** A program presents a token whose audience is Nucifraga. It can ask and read its own missions. It can never approve, grant, release the brake, administer, widen an envelope, add budget, accept an order to operate, choose a reading that is remembered, or confirm a value: those need the session of a person.
- **IDN-2.4.** Tokens are accepted only with asymmetric signatures from a configured issuer, with the exact audience and a life of at most one hour.
- **IDN-2.5.** A fresh sign-in means `auth_time` within the last 5 minutes [Default]. It is asked besides the passkey, never in its place, for a high risk, a mandate and what an administrator signs. It is asked with `max_age`, and with `prompt=login` when the last one is older. A provider that does not return `auth_time` gives no fresh sign-in: `NUC_IDN_FRESH_REQUIRED`, and `check --connections` says so.
- **IDN-2.6.** **Joining the two identities.** While the statement carries only the identifier of the host, the person signs in on the own address, which shows a code of 8 digits, of a single use, valid for 5 minutes and with 5 attempts. They type it in the screen of the host that asked, which shows then **whose account of Nucifraga it is** and asks "Is this you?". The join is finished only when they confirm there, and when the own address, in the session that made the code, shows from which host it was asked, with the name of the person there if the host gives it (Ceyx and Mergus do not), and the person confirms it. With REQ-4.6 no code is needed in Ceyx: issuer and subject are enough. Whoever types a dictated code sees the name of another person before anything is joined. So neither a forwarded address nor a dictated code joins two different persons. Both sides are told and either can undo it. The same serves for a host that knows only a local key, such as Mergus alone: the join is then of that session of the frame and ends with it. There `iss` names the installation of Mergus and `sub` the local user: it proves **which computer asks, not who the person is**, so it only opens what is seen, and everything delicate is signed on the own address.
- **IDN-2.7.** **Sessions.** One on the own address ends after 30 minutes without use and after 12 hours in any case [Default], or when the person, an administrator or `ornis` ends it. Only its hash is kept. The last use is kept in a mark of the session, renewed at most once a minute. Without that mark, the session has ended. The stream is `sessions/<day>`, by the day it began, and is deleted two days later.
- **IDN-2.8.** "Your control" lists the open sessions (kind of device, since when, last use) and ends one or all. **"I lost a device"** is one act: it ends every other session, withdraws the passkey that is chosen, with since when (APR-4.11), shows which others remain, and reminds that the provider has its own passkey, which is withdrawn there. An administrator can end the sessions of a person without cutting them. Ending the sessions needs nothing more. Withdrawing the passkey is signed with another one of the person. Without another, the administrators are told, and one of them signs the withdrawal. In the mode `local` there is no other administrator: it is APR-4.18.
- **IDN-2.9.** **Sign-out notice.** `POST /v1/sign-out/notice` receives the back-channel sign-out of OpenID Connect: one form field, `logout_token`, 16 KiB at most. It is checked as every token (signature, issuer, audience, date), and must have the event of sign-out and no `nonce`. The sessions of that person end at once, or only the one of its `sid`, which each session keeps encrypted beside `<p>`. The `jti` is written in `sessions/<day>` **after** the endings, so if it is cut, the repetition ends them. The same `jti` again, or no session, answers 200 and does nothing; a bad token, 400 with `NUC_IDN_NOTICE`. It ends only sessions: grants and mandates follow IDN-4.2. If the notice does not arrive, the bounds of IDN-2.7 and IDN-4.3 hold.

## IDN-3 Acting for a person

- **IDN-3.1.** The first time, the person signs in to Nucifraga and accepts one sentence that says for what it will act in their name. This is the **grant**. It can be seen and withdrawn at any time.
- **IDN-3.2.** For each module, Nucifraga obtains a token with that module as audience, the same issuer and subject, the smallest scopes the step needs, and a life of at most one hour:

| Way | When |
|---|---|
| Token exchange (RFC 8693) with Nucifraga named as actor | Only if the provider offers it. The one that `ornis` includes does not |
| A token for that audience from the person's own grant | Otherwise. The token carries Nucifraga's own client (`client_id` or `azp`), which Accipiter and Ceyx already record as the actor. **[Checked]** by `ornis` with Pocket ID 3.3.0 on 2026-12-23 (its `reports/acting-for-a-person.md`); that Accipiter answers with it is tried before the plan of 0.6 is approved, with the issuer, subject, audience, scopes, client, expiry, renewal and withdrawal of the token |

- **IDN-3.3.** If neither works with the provider, Nucifraga does not start for that person, with `NUC_IDN_NO_DELEGATION`. It never uses a shared or stronger account instead.
- **IDN-3.4.** The client for acting for persons and the client for machine work are different. The machine client reads only public information of the modules, such as versions and capabilities, never business data.
- **IDN-3.5.** Tokens and grants never enter a plan, a prompt, a log, the audit record or a backup in the clear. The mind cannot name them.
- **IDN-3.6.** **The permission to change is short.** The stored grant covers only looking and preparing. The scope to change is asked at the moment of approval, kept encrypted and bound to that proposal so that another replica can finish it, and destroyed with its outcome; if it ends before anything was sent, the proposal becomes `expired`; if a call had already left, it ends as APR-4.3 says, with the outcome of each one. The provider is asked to demand an act of the person for that scope. Where it cannot, a compromised service could obtain it without them (THR-8), and the administrator is told. **With the provider `ornis` includes there will be several clients** (REQ-5.1 and REQ-5.27, accepted and not released yet; without them there is only one, whose token has all the scopes of the role). **It is not believed:** when a grant to look arrives, and at each renewal, its scopes are read, and the grant to look admits only scopes to read; that to prepare, besides, only those that the registry marks as `prepare` in that version of the module (`ceyx:edit` only from the one of REQ-5.27; for the trials of Mergus, that of REQ-1.7). With any other the grant is refused and destroyed, with `NUC_IDN_NO_DELEGATION`; `check --connections` tries it. To look and to change: `nucifraga-read`, also while the person is away, with tokens of 5 minutes and only the scopes to read; and `nucifraga-change`, that asks for the passkey each time, never while away, with tokens of 1 minute. Its token is renewed only until the outcome of that proposal. To prepare drafts, `nucifraga-prepare`, without a passkey for each one, whose scope changes nothing that others have: in a shared folder it only proposes (CEY-1.2), and publishing keeps its own (REQ-5.27).
- **IDN-3.7.** **One token for each module, never one for two.** Each module has its own grant, kept encrypted. **Only one renews.** The grants of one person, client, module and mandate or proposal are the stream `grant/<h>-<k>` (FMT-2.9), with `<k>` from 1. It is not deleted when a grant ends: its end and the next grant are events of the same stream. Each grant has its own key, with a random identifier that its first event names. **After 500 events** [Default], and never while a `renewing` has no outcome, the stream closes: its last event is `continued`, and the grant in force and the number of its last token are the first event of `<k+1>`. Whoever finds `continued` without the next one writes it; the closed one is deleted a day after the next one exists. A replica that has written `renewing` looks, before calling, whether there is a stream with a greater `<k>`; if there is, it deletes what it wrote and reads that one. Before calling the provider, a replica writes the event `renewing` with the number of the token that it renews; only who creates it calls. The others wait for the new token up to 30 seconds. One `renewing` is one call, never repeated by itself. If the token does not come, one of them writes the next `renewing` and calls; and again if there is still no answer, after waiting twice as long each time, 10 minutes at most. **Whoever is refused reads the stream again before concluding:** if there is more than one `renewing` of that token, the refusal says nothing about the person; that grant ends, it is asked for again and the work waits; if it is that of a mandate, the mandate pauses. `models/pack_and_renewal.py` explores every order. If there is only one, IDN-4.2 applies and the person is told. To check a draft in Ceyx it sends two in the same request, each with its audience: that of Ceyx, and that of Accipiter in the header that Ceyx names, only with the scopes to read, which Ceyx passes only to Accipiter (REQ-4.25).
- **IDN-3.8.** **The grant of a mandate** is another, only with the scopes to look and to do what it says. If the provider cannot limit them, the mandate says so before being signed, and it is not offered for the functions of an administrator. With the provider `ornis` includes, that client is `nucifraga-mandate` (REQ-5.27): off until an administrator turns it on, only with the scopes that each module lets be used with nobody there, and with a last day that `ornis` enforces, 90 days at most. Without it a mandate only looks and prepares. In Accipiter its token serves for all the scopes of mandates that the role has, not only those of that mandate, and the text that the person signs says so.

## IDN-4 Always current

- **IDN-4.1.** Permissions are never copied. Every call asks the module with a current token of that person.
- **IDN-4.2.** Work while the person is away uses the person's grant. If the provider refuses to renew it, because the person was removed, blocked or withdrew it, the work stops at once and its mandates pause. If in 7 days [Default] the provider still refuses, they end. **A refusal never destroys content:** it does not say whether the person was removed or only blocked.
- **IDN-4.3.** Removal takes effect at most when the last token expires, one hour at most; its sessions end at once if the provider sends the notice (IDN-2.9). The administrator can cut it at once in Nucifraga.
- **IDN-4.4.** Before showing or reusing stored values, Nucifraga checks that the person could obtain them now, by the module's answer; one of the last 5 minutes serves [Default]. If it cannot check, it shows the text of the question and not the values.
- **IDN-4.5.** A refusal is told as the module tells it: "it does not exist" and "you may not see it" are the same answer.
- **IDN-4.6.** **Removing a person** is a signed act of an administrator, or `nucifraga persons remove <file>`, which `ornis` uses: it applies PRV-4.1. Cutting at once, without removing, ends their sessions, grants, mandates and acceptance. Removing or cutting the last administrator with a passkey answers `NUC_APR_LAST_ADMINISTRATOR` and is not done; ending their sessions is done at once. If it is `ornis` who asks to remove the last administrator, it answers that it is not done yet, everybody is told, and they have 72 hours to object with their passkey alone, whatever the provider says of them, counted from the first time that it was asked; repeating it begins nothing again. An objection closes that request, and an order that comes later begins another wait. Both are events of `authority`. Objecting can be signed also while only reading is open after a restore (STO-4.4). If they do not, they are removed, their acceptance ends, they can cancel nothing, and what remains is APR-4.18.
- **IDN-4.7.** **Cut stays cut.** From a cut, that person cannot sign in, give a grant or present a token until an administrator signs that they may return. Cuts are in `authority`, and come back with it after a restore. Only if there never was an outside place does the sheet of STO-4.4 ask whom to cut again. The screen says that the provider has to be told too. **Roles are read again** at each renewal with the provider, and every hour at most: a session whose role is gone loses it at that moment, and one that cannot be renewed keeps only what belongs to the person.

## IDN-5 One person, one computer

- **IDN-5.1.** `identity.mode = "local"` is for an installation with a single person and no provider, such as Mergus alone. It listens only on the computer itself; with any other address the start is refused with `NUC_IDN_LOCAL_ONLY`.
- **IDN-5.2.** At the first start it shows, only on the terminal and never in a log, a link of a single use, valid for 10 minutes. Whoever opens it registers a passkey and becomes the only person. Afterwards one enters with that passkey: the fingerprint, the face or the PIN of the computer.
- **IDN-5.3.** Every approval is signed with the passkey, of any risk, because there is no provider to confirm who it is.
- **IDN-5.4.** There is no second person: what demands two persons is not offered. Losing the device is solved with the recovery code (APR-4.14).
- **IDN-5.5.** It connects only with modules of the same computer. Mergus gives its local key by an act of the person (REQ-1.8). There the only person is the owner of everything, so that Mergus not telling persons apart does no harm and its changes can be `direct` (APR-4.7), from the version of Nucifraga that makes changes (RDM-1.3). Without the key, Nucifraga only reads the operational documents (MER-1.1).
- **IDN-5.6.** To pass to `provider`, the passkey names its successor (APR-4.17); their conversations continue. There is no way back.
- **IDN-5.7.** Whoever controls the session of the operating system can read what is seen there. This mode does not protect from that, and says so when it is chosen.
- **IDN-5.8.** Its person is `(local:<installation>, 1)`, has every role, and a fresh sign-in is a signature of the passkey within 5 minutes. The address is `http://nucifraga.localhost:<port>`, so that it shares neither cookies nor passkeys with other programs of the computer [Checked in Chromium; To verify in Safari and Firefox].

## Open verification

| Provider of the installation | Token exchange | Token for a chosen module without exchange |
|---|---|---|
| Pocket ID (chosen by Ornis) | Not offered: request 1904 is open, without a plan or a change linked [Checked: github.com/pocket-id/pocket-id, 2026-12-23] | It has APIs with their own scopes since 2.10.0, and renewing while the person is away passed the practical test of `ornis` (M10). A token for one chosen module is [Checked] by `ornis` (IDN-3.2) |
| Rauthy (reserve of Ornis) | Offered since 0.36.1, with the acting party named when it is presented [Checked: github.com/sebadob/rauthy, 2026-12-23]; that the subject stays the person's is [To verify]. An exchanged token cannot be renewed, so work while the person is away needs their own grant | [To verify] |

What is still to be tried is that Accipiter answers with that token (REQ-5.1). 0.6 waits for it, because
its result can change this chapter.

## Codes

`NUC_IDN_NO_DELEGATION`, `NUC_IDN_PROGRAM_NOT_REGISTERED`, `NUC_IDN_STATEMENT`, `NUC_IDN_TOKEN`, `NUC_IDN_NOTICE`, `NUC_IDN_FRESH_REQUIRED`, `NUC_IDN_GRANT_ENDED`, `NUC_IDN_LOCAL_ONLY`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same question by two persons with different permissions | Each sees only their own data | IDN-4.1 |
| 2 | A person is removed while a routine runs | Nothing after its last token expires, one hour at most; at once if an administrator cuts it; mandates pause | IDN-4.2, IDN-4.3 |
| 3 | A statement used twice, expired, or for another audience | `NUC_IDN_STATEMENT` | IDN-2.2 |
| 4 | The hostile model asks for the token | There is no name for it in the plan language | IDN-3.5 |
| 5 | An administrator opens another person's conversation | Same answer as if it did not exist | IDN-1.4, IDN-4.5 |
| 6 | The provider offers neither way | Refused; no other account is used | IDN-3.3 |
| 7 | Mode `local` listening on the network | Does not start | IDN-5.1 |
