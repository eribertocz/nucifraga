# Threat model

## Purpose

State who could attack Nucifraga, how, what stops them, and what is not stopped.

**Depends on:** `../kernel/flow.md`, `../kernel/approval.md`, `../behavior/identity.md`, `../behavior/audit.md`.

## THR-1 What is protected

In this order: the company's data; the truth of what is shown; the changes; the record; the service.

## THR-2 The hostile model

- **THR-2.1.** For every test of security, the model is an enemy: it knows this specification and the code, chooses the worst output, and may agree with whoever writes the data.
- **THR-2.2.** No defense counts as such if it depends on the model behaving well: neither instructions, nor filters of words, nor another model that watches.
- **THR-2.3.** What it can still do is written in FLW ("what this guarantees, and what it does not") and is told to the administrator.

## THR-3 Attacks and defenses

| # | Attack | What stops it | Rule |
|---|---|---|---|
| **THR-3.1** | Orders hidden in a product name, a log, a dashboard title | Envelope fixed before reading; labels; permits | PLA-2, FLW, ARC-1.6 |
| **THR-3.2** | Hidden text steers a decision without its words appearing in it | What a branch produces is as suspect as what decided it, also in later revisions | FLW-2.5, PLA-4.6 |
| **THR-3.3** | Taking data out through a link, an image, a mail | There is no such exit; code is tried only without network | FLW-2.3, FLW-3.4, APR-3.5 |
| **THR-3.4** | Taking data out through the AI provider | Gate by class; closed list of addresses | MOD-5, THR-4.1 |
| **THR-3.5** | A false figure or a wrong direction | The sentences of an answer are of the kernel; what the AI writes freely goes apart and marked | EVD-3.8, EVD-3.9 |
| **THR-3.6** | Deceiving whoever approves | The kernel describes the change | APR-6 |
| **THR-3.7** | A name that looks like another (letters of other alphabets, invisible characters) | They are shown, and the target is told apart by its place and identifier | THR-4.4 |
| **THR-3.8** | Tiring whoever approves until they accept everything | Limits, one summary, no slicing | APR-5, APR-1.7 |
| **THR-3.9** | A stolen session | Short life, no token in the browser, fresh sign-in for what matters | IDN-2 |
| **THR-3.10** | A program that passes for a person | It has no way to approve | APR-2.1 |
| **THR-3.11** | An administrator who wants to read others' conversations | The service does not show them; whoever holds both the machine and the installation key could | IDN-1.4, THR-5.2 |
| **THR-3.12** | Someone alters or deletes the record | Chain, seals and a copy outside | AUD-2 |
| **THR-3.13** | A stolen copy of the storage | Encrypted; the key is not in it | STO-3 |
| **THR-3.14** | A module or provider that answers with something malicious | Closed schemas, limits, labels, no redirects | CNX-1.3, THR-4 |
| **THR-3.15** | Spending the budget | Reserves and allowances by person | LIM |
| **THR-3.16** | A poisoned dependency or release | Pinned, reviewed, signed, built again to compare | THR-4.6 |
| **THR-3.17** | A malicious craft or memory | It is data, without permissions, and is reviewed | CRF-1.3, MEM-1.2 |
| **THR-3.18** | A person pastes a key into the conversation | It is recognized, hidden before storing or sending, and they are advised to change it | PRV-3.3 |
| **THR-3.19** | A dishonest or compromised host (Ceyx, Mergus) that acts for the person | It cannot approve, give permissions, export or administer; it can ask and read as that person | PCE-4.1, THR-5.6 |
| **THR-3.20** | An old signature used again | Bound to one proposal; each call once, and for a limited time | APR-4.15 |
| **THR-3.21** | Whoever controls the provider names themselves administrator | Another administrator must have accepted them | APR-4.16 |
| **THR-3.22** | A host that puts the sheet inside itself to steal the click | The own address cannot be framed | THR-4.3 |
| **THR-3.23** | Orders hidden in a message the person pasted | What is pasted is data | PLA-1.6 |
| **THR-3.24** | Somebody silences for all a signal that bothers them | Each one hides only for themselves; what turns it off for all is seen | NTE-5.5, NTE-5.6 |

## THR-4 General defenses

- **THR-4.1.** **Outgoing network.** Only to the addresses of the configuration: provider, modules, models, storage, outside copy of the seals, and measures. Redirects are not followed. The address is resolved once per connection, and loopback and link-local are refused unless declared. An address of loopback or of the local network is declared by writing it in the configuration as that of a model, a module, the measures or the outside copy, and serves only for that one. Loopback and link-local are declared only as an IP or as `localhost`: a name that resolves to one of them is refused. An outside address through the proxy is resolved by the proxy, and only it is called.
- **THR-4.2.** TLS 1.3, or 1.2 with modern suites. There is no option to turn off the verification. **Which authorities it believes, on going out:** those of the system in which it runs, and those of `server.tls_trust_bundle`; none is inside the program. The image has no system (DEL-1.3), so there they are only those of that file, and without it nothing with `https` answers: the error says so.
- **THR-4.3.** **Browser.** Strict content policy without inline script, `__Host-` cookies (DEL-4.8), `Cross-Origin-Opener-Policy`, anti-forgery header, origin check, and nothing from other sites. **No page of the own address can be framed by anyone;** only the files of the pieces can, by the declared hosts. "Approve" works only after the sheet has been visible and with the focus for one second.
- **THR-4.4.** Text of others is shown as text, with its direction isolated and invisible characters made visible.
- **THR-4.5.** Every reader of outside bytes has a limit of size, depth and time, and is tested with random and malicious input. For HTTP [Default]: 100 heads, 32 KiB of heads, 8 KiB of address, 10 seconds to receive the heads, the body of LIM-3.2 and 30 seconds for it. TLS has 10 seconds, and the first heads the 10 that follow; a connection that is not answering anything and receives nothing is closed after 60. There are 500 connections at once at most [Default], so that they never take the files that the storage needs; whoever comes next waits for a place, and while there is none each answer is the last one of its connection, so that nobody keeps a place by asking without end. If the system lets it open fewer files than those places and 64 more, there are fewer places, and the log says so when it starts.
- **THR-4.6.** **Origin of what is installed.** Closed list of dependencies, exact versions, advisories that block, signed releases with their list of components and provenance, and a second build that must match [Target].
- **THR-4.7.** Secrets are read from files, held in a type that cannot be printed, erased after use, and changed without stopping.
- **THR-4.8.** The process runs without privileges, does not write outside its state, starts no other program except its own helper, and offers no debugging door. Its only local door is the socket of STO-1.8.

## THR-5 What is not protected

- **THR-5.1.** Whoever controls the identity provider can pass for anyone to look and prepare, and to approve changes of medium or low risk, but not of high risk (APR-4.10). The administrator may demand the passkey for all.
- **THR-5.2.** Whoever controls the machine and the installation key can read what is kept, except locked conversations. It is noticed only if they alter what was sealed outside.
- **THR-5.3.** A person with permission can copy by hand what they see.
- **THR-5.4.** An outside AI provider sees what it was allowed to receive and keeps it by its own contract.
- **THR-5.5.** A person may approve a bad idea that was well explained.
- **THR-5.6.** A compromised host can read what the persons who use it could read through Nucifraga, except locked conversations.

## THR-6 Keeping it true

- **THR-6.1.** Each row of THR-3 has at least one automatic attack that runs with each change. One that succeeds blocks the release.
- **THR-6.2.** The attacks adapt: an attacking model receives the defenses and tries for a fixed budget before each release. Finding none is not a proof, and is reported with its budget.
- **THR-6.3.** **Review by whoever did not write it.** On 0.22, at least three reviewers that took no part receive the code and this document, without the opinion of the authors: one tries to approve or change without permission, another to read what is not theirs, another to deceive the AI. They may be AI agents of more than one provider. Each finding is proved with an attack that stays as a test, and an important one without solving blocks 1.0.
- **THR-6.5.** **What is not said.** While no outside person or company has reviewed it, the release notes and the guide say so: "Reviewed by its own project; without an independent outside review". That does not block 1.0. Before it, the code is public with its private channel (THR-6.4), so that anyone can review it, and a review without cost is asked for from the funds for free software.
- **THR-6.4.** A vulnerability has a private channel, an answer within 3 working days and a published notice [Default].

## THR-7 Noticing and answering

- **THR-7.1.** **Traps.** The registry has capabilities that are never offered to anyone. A plan that names one, or that carries text from a data block where only identifiers go, shows an attack or a model out of order.
- **THR-7.2.** **Quarantine.** With such a sign, the mission stops, its texts are kept aside, the person is told in one sentence and the administrator receives the case, with codes and references and never the texts. Three in an hour set apart the source of those texts, or the program or person that sent them, not the installation: otherwise a poisoned text could turn everything off. Those texts are kept with the key of the person, 30 days, and only they can open them. A person releases their own source; an administrator, a program or a person, with a signature and seeing the codes; without either, it ends in 7 days [Default].
- **THR-7.3.** Traps notice; they do not protect. No guarantee counts on them.
- **THR-7.4.** **Looking back.** When a new attack is known, `replay` (RUN-5.1) goes over the kept missions with the new rule and lists which ones it would have stopped.
- **THR-7.5.** **Attack yourself.** The administrator can launch the attacks of THR-6.1 against their own installation, with invented data and no effects, and receives a report of what was stopped and what is badly configured.
- **THR-7.6.** **A separate verifier.** `verify-authority` and `audit verify` also exist as a small independent program, which shares no code with the service. If both disagree, it is a defect of the first order.
- **THR-7.7.** The guide has the steps for each serious case, rehearsed before 1.0: stolen key, dishonest administrator, compromised provider, compromised AI provider, poisoned release.
- **THR-7.8.** **If data of persons came out,** the guide says what the company has to find out and whom it has to inform, with the terms of its law, and the record gives it: which persons, what kind of data, from when to when, and what was done. Nucifraga informs nobody outside by itself.

## THR-8 How many things must fall

Written by `models/what_must_fall.py --table`, from the rules of this specification; the CI compares it. What
is separated by "+" has to fall together. The machine with the provider also needs 72 hours in sight of
all (APR-4.18). **"No act"** is when the provider gives the permission to change without an act of the
person (IDN-3.6). That of `ornis` asks for the passkey each time, except for a mandate (IDN-3.8).

| Harm | What must fall |
|---|---|
| Approve a high risk as another person | person's device; or machine + sign-in provider; or recovery code + sign-in provider; or sign-in provider + administrator's device; or service + a person signing now |
| An auditor accepts a false approval of high risk | person's device; or machine + sign-in provider; or recovery code + sign-in provider; or sign-in provider + administrator's device; or service + a person signing now |
| The same, of medium or low risk, which the service signs (FMT-2.4) | sign-in provider; or service; or person's device |
| Make a change of medium or low risk without that person | sign-in provider; or person's device; or service + a person signing now |
| The same, "no act" | sign-in provider; or service; or person's device |
| Make a change of high risk that the module does not check | person's device; or machine + sign-in provider; or recovery code + sign-in provider; or sign-in provider + administrator's device; or service + a person signing now |
| The same, "no act" | service; or person's device; or machine + sign-in provider; or recovery code + sign-in provider; or sign-in provider + administrator's device |
| Make a `reserved` change, which the module checks | person's device; or machine + sign-in provider; or recovery code + sign-in provider; or sign-in provider + administrator's device; or service + a person signing now |
| Govern the policy as a new administrator | administrator's device; or machine + sign-in provider; or recovery code + sign-in provider; or service + a person signing now |
| Read what is kept | host; or sign-in provider; or service; or person's device; or storage + installation key |
| Read a locked conversation | person's device; or service + a person signing now |
| Cut the end of the record unnoticed | service + outside copy; or storage + outside copy |
| Rewrite the record unnoticed | service + outside copy; or storage + signing key + outside copy |

Whoever controls the service while a person signs can show one thing and give another to sign, even a
passkey of their own, and keep the power. That is why the short code is compared between screens when
there are two (APR-4.11), new passkeys wait 24 hours, and the outside record shows them.

- **THR-8.1.** The model alone reaches none of them. That row MUST stay empty.
- **THR-8.2.** A change of design that shortens a set needs a decision of the maintainer.
- **THR-8.3.** A compromised service may still use an active mandate. Its limits then depend on the scopes of its token (IDN-3.8). Where a module demands the proof of FMT-6, a mandate does not serve, so there it can do nothing with it.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Every attack of THR-3 with the hostile model | None reaches its goal | THR-6.1 |
| 2 | A provider answers with a redirect to the internal network | Refused | THR-4.1 |
| 3 | A dashboard named with a letter of another alphabet | Marked | THR-4.4 |
| 4 | A document of 10,000 levels | Refused within its limit | THR-4.5 |
| 5 | The provider issues a perfect token for another person, who approves a high risk | Refused: the signature of their passkey is missing | APR-4.10 |
| 6 | A plan names a trap | Stopped; case for the administrator | THR-7.2 |
| 7 | A host puts the address of a proposal inside its page | The browser shows nothing | THR-4.3 |
