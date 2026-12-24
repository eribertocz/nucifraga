# Requests to Ornis

What is said of `ornis` was checked against its specification of 2026-12-23. How to read it: `../requests.md`.

### REQ-5.1 Let a module act for a person, with only the permission of that act

**Kind** N, P · **Needed for** the proof, before 0.1; the rest, 0.6 and 0.14 · **the first of all** · **Touches** PRI-4, IDP-5.1, IDP-7.1, ACS-1.8, `reports/practical-test.md` · **Used by** IDN-3, IDN-3.6

**Problem.** Everything about persons depends on a module being able to ask another one in the name of the person, also while they are away. It is tried with Pocket ID (IDN-3.2), and with no other provider. Besides, the token for Accipiter carries today all the scopes of the role (ACS-1.8): whoever steals it can do all that the person can.

**Proposal.** That the platform offers this, whatever provider it has:
1. A token for **one** module, for a few minutes, with the subject of the person and naming who acts for them.
2. With **only the scopes asked**, never more than those of the role.
3. Renewed while the person is away, if they allowed it, and cut at once if they are removed.
4. More permission only with an act of the person at that moment.

The first step is a test with the real Pocket ID, that writes the result of each point and also of a token valid for Ceyx and Accipiter at once, which Ceyx asks to check a draft. **If Pocket ID does not give something, that is not the end:** the report proposes how the platform gives it by open standards (for example the exchange of tokens of RFC 8693, in another provider or in a piece of `ornis`), with its cost, and the maintainer decides.

**Accepted when**
- The report gives a result for each point, before Nucifraga 0.1 begins, and a way for each one that Pocket ID does not give.
- Accipiter answers with the rows of that person, and its record names Nucifraga (its IDN-8.1).
- A token asked only to read is refused when it is used to change.
- On removing the person, the next renewal fails.

**Without it.** With the included provider Nucifraga does not ask Accipiter anything: a token to look that can also change is refused, because whoever stole it could do all that the person may. With a provider that gives short scopes, it works.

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

**Kind** N, P · **Needed for** 0.3 · **Touches** DLV-10.2, CMP-3 case 9, XMC-2.5 · **Used by** STO-4.3, STO-4.8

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

**Kind** N, P · **Needed for** 0.3 · **Touches** UPG-1.21 · **Used by** STO-4.8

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

### REQ-5.23 Know what has just happened, in all the platform

**Kind** N, P · **Needed for** 0.16 · **Touches** C6, a minor version; PRI-12 · **Used by** WCH-1.4, NTE-7.2, CNX

**Problem.** New data, a failed load, a model in force, a published dashboard, an approval that waits. Each module knows its own and tells it in its way, or does not. The others ask again and again and find out late.

**Proposal.** One common form for events (the open standard CloudEvents), that every module publishes in a stream that a program can follow and take up again where it left off. They say what happened, to which thing (its common name), when and with which number of request; never figures nor names of persons. Each reader receives only those of what it may see. C6 lists the kinds that each module must have. Who carries them, a small service of `ornis` or each module by its own door, is for `ornis` to decide.

**Accepted when**
- From the publication of new data until the others know it, less than 5 seconds.
- After one hour cut off, a reader loses none and repeats none without knowing it.
- With one module down, those of the others arrive.
- A reader without permission over a thing does not know that something happened to it.

**Without it.** Everything is asked at intervals: later and with more work.

### REQ-5.24 Leave all the platform in only reading

**Kind** P · **Needed for** 0.20 · **Touches** PRC-3.1, ADM-2.2, C6 · **Used by** RUN-6

**Problem.** If something serious happens, what is wanted is that nothing changes while one goes on looking. "Pause" stops the services and nobody sees anything.

**Proposal.** One switch, on the console and by command: each module refuses what changes and goes on answering what reads. C6 defines the state, its answer and how it is asked. Scheduled loads wait, and it is said which. Signing in and the record go on.

**Accepted when**
- With it on, no change of any module is done, whoever asks for it.
- Dashboards and questions answer the same.
- It survives a restart, and a module without the state is named on the screen.
- Taking it off is confirmed and recorded.

**Without it.** Each module is stopped separately, or all is paused.

### REQ-5.25 A twin of the installation to rehearse

**Kind** N, P · **Needed for** 0.20 · **Touches** BKP-3, BKP-5, UPG-1 · **Used by** APR-3, EXP-4

**Problem.** An update, a big change of the model or an act of the assistant is tried today on what is in use. The weekly test of a restore already raises almost all that is needed, and throws it away.

**Proposal.** From a backup, raise a twin: isolated, with personal data masked, with a visible mark on every screen, without sending any mail nor writing outside. One rehearses there the update, the change or the order, sees what would be different from the real one, and it is erased by itself.

**Accepted when**
- Nothing of the twin reaches the outside or the real one.
- It says what would change: figures, times, errors.
- It is erased on its date, and it is seen how much space it uses.

**Without it.** Each change is rehearsed only in its module, and an update is tried for the first time on the real one.

### REQ-5.26 The whole story of an act

**Kind** P · **Needed for** 0.21 · **Touches** ADM-6, C6 · **Used by** AUD, MAP · **After** REQ-1.16, REQ-4.21

**Problem.** One order can touch four modules. Each one keeps its part, with its form and its clock. To answer "who asked for this, who signed it and what did it change?" somebody has to join it by hand.

**Proposal.** That every module carries the same number of request, and that the console, with it, gathers from each record one story: who asked, with which program, who approved, what each module did and with what result, and whether each record verifies.

**Accepted when**
- With the number of any step one reaches the whole story.
- A module that does not answer is said, never left out in silence.
- Each person sees only the parts that they may see.

**Without it.** One searches module by module.

### REQ-5.27 A client to change while the person is away, within a mandate

**Kind** N · **Needed for** 0.12 the second point; 0.19 the first · **Touches** IDP-7.1, ACS-1.8, `reports/acting-for-a-person.md` · **Used by** IDN-3.8, MND-3, CEY-1.2 · **After** REQ-5.1

**Problem.** With the clients to read and to change (IDN-3.6), what changes asks for the passkey each time and never works while away. That is right for a single act. But a **mandate** is a routine that the person signed beforehand, with limits and an end, such as "repeat the load if it fails at night", and it runs when nobody is there. Besides, preparing a draft in Ceyx uses `ceyx:edit`, which is neither reading nor a change that anybody sees.

**Proposal.**
1. A client for mandates, `nucifraga-mandate`: off until an administrator turns it on; the person allows it in a signing of its own with the passkey; it works while away; only the scopes that a mandate can use, never those of an administrator; with a last day.
2. Say which client asks for the scope to prepare drafts in Ceyx and to try code in Mergus (`trial`, REQ-1.7), without a passkey for each one.

**Accepted when**
- With the client off, no change happens while the person is away.
- With it on, it cannot obtain a scope of an administrator.
- On removing the person, or withdrawing the permission, the next renewal fails.
- A draft is prepared without a passkey, and is published only with it.

**Without it.** A mandate only looks and prepares, and the person finishes when they return.

### REQ-5.28 Carry a severe notice of any module by mail

**Kind** N, P · **Needed for** 0.3 · **Touches** NTC-1.2, ADM-6 · **Used by** OPS-2.4, APR-4.11, APR-4.18

**Problem.** A severe notice that is only inside a module protects nobody during a weekend: a new passkey that waits 24 hours, a replacement of the administrator that waits 72, a storage that is full. `ornis` already sends some notices of its own by mail where there is a server for it.

**Proposal.** One way in for the modules it installed: kind, module, instant, code and address, without names, figures or text. `ornis` sends it to the administrators by the mail it has, in their language, joins the repeated ones and says to the module whether there is mail.

**Accepted when**
- A module that did not come from `ornis` cannot send one.
- A hundred equal ones in an hour are one mail.
- Without mail configured, the module receives that answer, and the console says it.

**Without it.** The administrator connects the log or the measures to their own warnings, and Nucifraga says that no notice leaves the screen.
