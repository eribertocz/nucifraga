# Requests to Ornis

What is said of `ornis` was checked against its specification of 2026-12-23. How to read it: `../requests.md`.

### REQ-5.1 Prove that Nucifraga can act for a person

**Kind** N · **Needed for** before 0.1; **the first of all** · **Touches** IDP-5.1, IDP-7.1, ACS-1.8, `reports/practical-test.md` · **Used by** IDN-3, IDN-3.6

**Problem.** Everything about persons depends on Pocket ID giving Nucifraga a token to ask a module in the name of the person, also while they are away. Nobody has tried it, and there is no other provider tried. Its client does not have permission to renew.

**Proposal.** Prove it with the real Pocket ID and write the result of each point, whatever it is: a token for one chosen module, with the subject of the person and naming Nucifraga; renewed without the person; accepted by Accipiter; with the form that Ceyx asks (its SGN-8), whose door for programs does not exist until its 0.15; a token valid for both at once, which Ceyx needs to check a draft; and whether more permission can be asked only when approving. If it is possible, give that client permission to renew (`offline_access`), as that of Ceyx.

**Accepted when**
- The report gives a result for each point, also for what is not possible. A "no" is a valid result: with it, Nucifraga changes before being built.
- For Accipiter it says whether the rows are those of the person, and whether its record names Nucifraga (its IDN-8.1).

**Without it.** It is discovered late, with the module half built.

### REQ-5.2 A list of functions that a program can read

**Kind** N, P · **Needed for** 0.20 · **Touches** C6, a minor version (DLV-1.3, DLV-1.4) · **Used by** CAP-1.3, CAP-3.3, CNX-1.10

**Problem.** To know that Nucifraga can do all that a person does, one has to compare lists. Today they are taken out of texts.

**Proposal.** An **optional** field in the sheet that names a file with the functions of the module: identifier, kind (route, command, tool), permission, first version, and whether it is open to programs. Nucifraga gives the schema.

**Accepted when**
- `ornis-delivery check` verifies that it is there and its hash.
- A module without it has no finding.
- In a module that has it, its own CI fails if the file and the module disagree.

**Without it.** The list is still taken from texts, more fragile.

### REQ-5.7 Read the installation by program

**Kind** N, P · **Needed for** 0.20 · **Touches** ADM-1.2, ADM-1.4, ADM-1.5, ADM-2, ADM-6, NET-5.2 · **Used by** ORN-1.2

**Problem.** The state, the versions, the record and the notices of the installation are only on its console. `ornis` has no audience or scopes for a program.

**Proposal.** A door that only reads them, with the token of an administrator or auditor, on the internal network like the console.

**Accepted when**
- Whoever is not one of them receives nothing.
- No route changes anything.
- One-time links and keys never appear.

**Without it.** The person looks at it on the console.

### REQ-5.8 Two sentences about the passkey with which one approves

**Kind** N · **Needed for** 0.3 · **Touches** DLV-12.1, PRI-7 · **Used by** APR-4.10, IDN-5

**Problem.** C6 says that no module stores a credential of a person. Nucifraga keeps the **public** part of a passkey, which is no secret, to check who approved.

**Proposal.** That C6 says: (1) the public key with which a person approves is not a credential to enter; (2) DLV-12.1 speaks of what `ornis` installs, not of a mode that a module offers outside it, such as Nucifraga alone on one computer.

**Accepted when**
- DLV-12.1 says both things.
- `ornis` never writes `identity.mode = "local"`.
- Installed by `ornis`, one enters Nucifraga only through the provider.

**Without it.** The strong approval contradicts the contract, and one could approve only with a fresh sign-in, which is weaker.

### REQ-5.9 A place outside for the seals of any module

**Kind** N, P · **Needed for** 0.3 · **Touches** BKP-4.1, OPEN-10, C6 · **Used by** FMT-4.5, FMT-4.6, STO-4.4

**Problem.** The outside copy of the seals exists only for Accipiter. The choice of time-stamping keeps only hashes, and Nucifraga needs also the content, to know after a restore who was removed.

**Proposal.** A field in the sheet with which a module names the key of its outside place, and a folder outside the machine, writable only by that module.

**Accepted when**
- The files of Nucifraga appear in that folder.
- If the person chose only time-stamping or nothing, the console says that Nucifraga has no outside copy.

**Without it.** The administrator configures it by hand, or there is a permanent warning.

### REQ-5.10 The roles of persons in Nucifraga

**Kind** N · **Needed for** 0.3 · **Touches** ACS-1.4, ACS-1.9 · **Used by** IDN-1.3

**Problem.** ACS-1.4 writes the roles only in Ceyx and Accipiter. Without them nobody enters Nucifraga.

**Proposal.** Its column in ACS-1.4, for the seven groups. C6 does not change: Nucifraga publishes one name for each combination (`reader`, `author`, `administrator`, `auditor`, `reader-auditor`, `author-auditor`, `administrator-auditor`).

**Accepted when**
- Each of the seven groups gives exactly its roles.
- A group without mapping gives nothing.

**Without it.** The administrator writes them by hand.

### REQ-5.11 What a module may do after a restore

**Kind** N, P · **Needed for** 0.2 · **Touches** DLV-10.2, CMP-3 case 9, XMC-2.5 · **Used by** STO-4.3, STO-4.8

**Problem.** C6 asks that, after a restore, a module answers as when the copy was made. An approval of last week must not be executed because of a restore.

**Proposal.** That a module may start in a declared state of only reading until an administrator signs, and that `ornis` shows it and does not count it as a failure.

**Accepted when**
- In that state `/readyz` answers 200.
- The test of a restore compares what is read, not what is written.
- The console says what to sign and where.

**Without it.** Nucifraga does it anyway, and the check of `ornis` would see a difference.

### REQ-5.12 Administer the installation by program, with the proof of a person

**Kind** N, P · **Needed for** 0.20 · **Touches** ADM-1.4, ACS-3.5, ADM-5.3, ADM-8.1, IDP-8.4 · **Used by** ORN-1.2, CAP-4 · **After** REQ-5.7, and FMT-6 published (Nucifraga 0.5)

**Problem.** Every act needs the session of the console and a fresh sign-in, so by conversation it can only be explained.

**Proposal.** Open to a program, always with the proof of FMT-6 signed with the passkey of an administrator: people and roles, backup, restore, updates, pause, address, provider, growth, certificates, changing keys, outside copy and diagnostic report. The proof replaces the fresh sign-in only for that act. Rescue and uninstalling are not asked: they stay on its console.

**Accepted when**
- Without the proof nothing changes.
- Each act returns a task number, and ends although Nucifraga stops.
- One-time links never appear in an answer.
- With another task running, it answers `ORN_ADM_BUSY`.

**Without it.** They are explained, and the person does them on the console.

### REQ-5.13 Signals in its console

**Kind** N, P · **Needed for** 0.18 · **Touches** EXP-7.3 to EXP-7.5 · **Used by** NTE-2.2, NTE-4 · **After** REQ-4.11

**Problem.** Nucifraga can say what an update changes for this company, and has nowhere to say it there.

**Proposal.** The same place for signals that Ceyx defines, one for each section of the console, with its sketch approved as EXP-7 asks.

**Accepted when**
- With Nucifraga off or slow, the console is the same.
- What it draws is only data, with the name of its author.

**Without it.** It is said only in Nucifraga.

### REQ-5.15 Tell every module that an upgrade was undone

**Kind** N, P · **Needed for** 0.2 · **Touches** UPG-1.21 · **Used by** STO-4.8

**Problem.** On undoing an upgrade, a module finds itself behind its own outside seals, as in an attack. `ornis` leaves a note only for Accipiter.

**Proposal.** The same note for every module with an outside copy, and its form published: module, instants, versions and who asked.

**Accepted when**
- Nucifraga shows the note beside the gap.
- The note does not replace the signature of an administrator.

**Without it.** The administrator signs without that explanation.

### REQ-5.17 Orders to a running module about a person

**Kind** N, P · **Needed for** 0.3 · **Touches** OPEN-2, OPEN-3, DLV-5.6, PRC-1.5, BKP-5.6, IDP-6 · **Used by** DEL-4.1, IDN-4.6, PRV-4.3

**Problem.** `ornis` wants to end the sessions of a person and pass joined accounts, and Nucifraga plans those commands (DEL-4.1). But C6 has no field for them, does not let them carry a person, and runs commands in a container without network, which cannot reach the running service.

**Proposal.** Optional commands in C6 with `{issuer}`, `{subject}` and `{file}`, and a stated way to reach the running service: end sessions, remove a person, apply and undo joined accounts, and count who would lose private content because they have no passkey. `ornis` uses them also after a restore, before opening, for the persons removed since the copy; and shows that count before changing the provider.

**Accepted when**
- Each one works installed on a computer and on a server.
- Repeating it does no harm, and its result is recorded.
- A person removed after the copy is not there when the service opens.

**Without it.** The administrator does it in each module by hand.

### REQ-5.18 A client for work without persons

**Kind** N · **Needed for** 0.3 · **Touches** IDP-7.1, DLV-6.7; IDN-8.3 of Accipiter · **Used by** IDN-3.4, CAP-1.3 · **After** REQ-3.8 for the lists of Accipiter

**Problem.** Nucifraga reads versions and capabilities when nobody is there, with a client apart from that of persons. `ornis` creates only one, and Accipiter refuses those that are not on its list.

**Proposal.** Create it, write it by a binding of C6, and write it in the list of machine clients of Accipiter by another optional binding, which Accipiter declares in its sheet (REQ-3.8). The same binding serves for its list of agents.

**Accepted when**
- The check of capabilities works with nobody signed in.
- That client reads no data.

**Without it.** The administrator creates it by hand.

### REQ-5.19 Add Nucifraga to an installation that already exists

**Kind** N, P · **Needed for** 0.3 · **Touches** IDP-4.4, DLV-6.7, UPG-1.10, CMP-1.3 · **Used by** DEL-2.1

**Problem.** Clients and secrets are made only on installing. Today's companies will already have `ornis` when Nucifraga arrives, and no step of an upgrade makes them.

**Proposal.** That an upgrade that adds a module makes also its client, secrets, name, certificate and network rule. With the company's own provider, it shows again the list of what to create.

**Accepted when**
- An installation without Nucifraga is upgraded and it opens.
- If it fails, everything is as before.
- The other modules keep their secrets.

**Without it.** One would have to install everything again.

### REQ-5.20 The first administrator without a terminal

**Kind** N · **Needed for** 0.3 · **Touches** INS-6.1, EXP-1.2 · **Used by** APR-4.11, CFG-1.4

**Problem.** The first administrator of Nucifraga registers with a one-time link that a command gives. `ornis` promises that nobody needs a terminal.

**Proposal.** That `ornis` runs `nucifraga enroll` at the first start and shows the link only to its first administrator, as it does with its own.

**Accepted when**
- No terminal is needed.
- The link serves once and is in no log.

**Without it.** A command, once.

### REQ-5.21 A way out to the AI model

**Kind** N, P · **Needed for** 0.7 · **Touches** NET-5.5, INS-4.9, CFG-3.2 · **Used by** MOD-5

**Problem.** Installed on a server, a module reaches only the other modules and the provider of identity. It would reach no AI model, neither outside nor on another machine of the company. Nor does it know the proxy of the company.

**Proposal.** That the administrator can declare on the console the outside addresses that a module may reach, and that `ornis` passes it the proxy by a binding of C6.

**Accepted when**
- A declared address answers, and any other stays closed.
- The console lists them.
- By default there is none.

**Without it.** On a server, Nucifraga works only without a model.

### REQ-5.22 Connect Nucifraga with Ceyx on installing

**Kind** N, P · **Needed for** 0.13 the door for programs; 0.14 the rest · **Touches** DLV-6.6, DLV-6.8, C6 · **Used by** CEY-1.7 · **After** REQ-4.12

**Problem.** `ornis` may write only the keys of its bindings, and none turns on the program door of Ceyx, adds a guest or says which group sees it.

**Proposal.** Three optional bindings: the door for programs, the manifests of the installed modules, and which groups have each permission of a module. They are written when both are installed and taken away when one leaves.

**Accepted when**
- On a new installation, a reader sees Nucifraga in Ceyx, and `nucifraga check --connections` finds nothing missing.
- On removing Nucifraga, Ceyx starts without a trace of it.

**Without it.** The administrator writes those keys by hand.
