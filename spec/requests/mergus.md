# Requests to Mergus

What is said of Mergus was checked against its specification of 2026-12-23. How to read it: `../requests.md`.

### REQ-1.1 Read Mergus from another machine, for a person, by a program

**Kind** N, P · **Needed for** 0.19, better in 0.11 · **Touches** roadmap 1.4, `ui/api.md`, MG-REQ-1431, decision 0138 · **Used by** MER-1.1

**Problem.** Today the door of Mergus is only of the same computer. Its roadmap opens it to other people in 1.4, and does not say that a program may act for one of them. Its release sheet declares no `serve`, so in an installation of `ornis` there is no server of Mergus to ask.

**Proposal.** Bring forward from 1.4 the part that only reads: `GET /api/v1` with an OpenID Connect access token whose audience is Mergus, and `commands.serve` in the sheet. If the token names a program (`act`, `client_id` or `azp`, as IDN-8.1 of Accipiter), the actor is `agent` with `on_behalf_of` (MG-REQ-0264).

**Accepted when**
- A token for another audience gets 401.
- What a program reads is recorded with the program and the person.
- No route that changes something accepts these tokens yet.
- `ornis-delivery check` accepts the sheet with `serve`.

**Without it.** On a server, Nucifraga knows of Mergus only the freshness that Accipiter gives.

### REQ-1.2 Permissions of each person in that server

**Kind** N, P · **Needed for** with REQ-1.1 · **Touches** MG-REQ-1410.2, MG-REQ-1440.2, decision 0082 · **Used by** MER-1.2, MER-2.3, APR-4.7

**Problem.** Outside a host, whoever enters sees and does everything. MG-REQ-1410.2 and decision 0082 leave restricting to the host.

**Proposal.** In server mode, take the four permissions that exist (`view`, `operate`, `change`, `promote`), and that of only trials (`trial`, REQ-1.7), from a claim of the token, with its name in the configuration, and check them on every request. Mergus still keeps no users or roles.

**Accepted when**
- With only `view`, asking to run gets 403 and nothing starts.
- A token without that claim gives no access, never "everything".
- The local key of one computer works as today.

**Without it.** Only authors and administrators see the operation, and Nucifraga changes nothing in Mergus.

### REQ-1.4 Say which metrics a change of a table affects

**Kind** P · **Needed for** — · **Touches** MG-REQ-1423, MG-REQ-1317, MG-REQ-0299.2, roadmap 0.11 and 0.13

**Problem.** The roadmap calls the contract of dependencies "to be specified". Menura publishes it since its 0.8.0 (`menura.model_dependencies`), so it is already in the version Mergus uses.

**Proposal.** Adopt it: join its `physical_inputs` with the changed columns, and give the affected metrics on the screen and in `review --json`. Decide who sees them, because that document is not filtered by person. It gives metrics, not dashboards: take that word out of MG-REQ-1423.2.

**Accepted when**
- Changing a column lists every metric that uses it, on the screen and in `review --json`.
- Without a semantic model it says "metrics not known".

**Without it.** Nucifraga joins it by itself.

### REQ-1.6 Administer from the door, not only by command

**Kind** N, P · **Needed for** 0.20 · **Touches** MG-REQ-1433.4, MG-REQ-1440.2, MG-REQ-1307, MG-REQ-1009 · **Used by** CAP-3.4, CAP-4.3, CAP-4.4 · **After** REQ-1.2, and FMT-6 published (Nucifraga 0.5)

**Problem.** The door can carry any command (MG-REQ-1433.4), but nothing says that these are open nor with which permission.

**Proposal.** Open `backup`, `backup verify`, `restore-table`, `forget` and `python install` and `remove`, with a permission of its own, `administer`, and the typed word of MG-REQ-1307. Asked by a program, `forget` and `restore-table` demand also the proof of FMT-6, because they cannot be undone. For secrets, an address that opens Mergus's own form: Nucifraga never carries the value. `restore`, `migrate` and `upgrade` are not asked: they belong to the installer.

**Accepted when**
- Without `administer`, 403.
- `forget` without the typed word, or from a program without the proof, changes nothing.
- No answer, record or log holds the value of a secret.

**Without it.** Nucifraga shows the exact command and the person runs it.

### REQ-1.7 Try a set of changes without touching anything

**Kind** N, P · **Needed for** 0.12 · **Touches** MG-REQ-1208, MG-REQ-1205, MG-REQ-0688, MG-REQ-0134 · **Used by** APR-3.5, EXP-4.5, EXP-4.7, BLD-1.2 · **After** REQ-1.8 on one computer, REQ-1.1 and REQ-1.2 on a server

**Problem.** The trial that is planned works on the current branch of a folder. Code that an assistant has just written is in no branch, and there is no way to hand it over.

**Proposal.** A route of its door for a trial that receives changed files (path, content and the commit they start from) and runs them in a temporary environment, erased at the end: personal columns masked, without network, secrets or publication. It answers what `mergus review` does, plus the engine's plan with rows read and time, and says `trial: true`. It demands a permission of its own, `trial`, that changes nothing and that Mergus gives to whoever has `change`: so an assistant can correct what it wrote without holding the permission to change. While Mergus has no permissions by table, whoever has it sees in the trial all the tables, masked: the sheet of its configuration says so.

**Accepted when**
- An error says its code, file, line and column when the engine gives them, the step, and the names that exist and are near; the value that caused it comes in a field of its own, masked if its column is personal. The native message of the engine and, in Python, its traceback with the files of the project come whole in another field. As the trial runs over masked columns, they quote no personal value; their paths are relative to the project.
- Afterwards the project, Git and what is published are byte for byte the same.
- Code that opens a file or the network fails.
- No personal value appears in the answer, the native message and the traceback included.
- It ends at a stated limit of time and rows.
- With only `view` and `trial`, a trial works and any change gets 403.

**Without it.** The person sees all the code and authorizes each trial, or runs it.

### REQ-1.8 Let another program in on one computer

**Kind** N · **Needed for** 0.11 · **Touches** MG-REQ-1430, MG-REQ-1431 · **Used by** IDN-5.5

**Problem.** Only the browser that opened Mergus enters. The address and its key are new each time it starts, so another program has nothing stable to use.

**Proposal.** In `mergus ui`, an act "Connect a program" that gives a credential with a name, which survives restarts. The person chooses "only read" or "read and act", and "read and try" once REQ-1.7 exists, sees the list and withdraws any. The program finds the present address in a file that only that user can read. The checks of `Host` and `Origin` stay.

**Accepted when**
- Withdrawn, the next request gets 401.
- With "only read", acting gets 403.
- It works after restarting, and is not accepted from another machine.
- The record names the program.

**Without it.** With Mergus alone, Nucifraga only reads the reports that the same user can read.

### REQ-1.9 Prove to a guest who is asking

**Kind** N, P · **Needed for** its 1.2 · **Touches** MG-REQ-1441, MG-REQ-1439 · **Used by** PCE-6.4, IDN-2.6

**Problem.** Its 1.2 already plans Nucifraga as a guest. It does not say how the server of Mergus proves that a request is its own.

**Proposal.** Sign each request with the same statement that Ceyx uses with its guests (CON-22.3 of Ceyx). Say where the public key is, and what `iss` and `sub` are when Mergus knows no persons.

**Accepted when**
- A repeated, altered or expired statement is refused (kit of Ceyx).
- With Nucifraga off, the screens of Mergus are the same.

**Without it.** Inside Mergus alone there is no Nucifraga.

### REQ-1.10 Correct what its texts say of this module

**Kind** P · **Needed for** — · **Touches** `contracts/consumers.md`, decisions 0014 and 0015

**Problem.** They call it "Mimus". `consumers.md` says that it uses commands and only proposes; decision 0014 says that an agent does everything a person does.

**Proposal.** Correct the name and that row: it uses the HTTP door, proposes changes of files, and runs and promotes with the approval of a person. A new decision amends the two old ones.

**Accepted when** no text in force says "Mimus", and the row, the decisions and MG-REQ-0191 agree.

**Without it.** Two texts of the platform disagree.

### REQ-1.11 Run and promote from the door

**Kind** N, P · **Needed for** 0.19 · **Touches** MG-REQ-0191, MG-REQ-1433, MG-REQ-1440.2 · **Used by** MER-2.3, MND · **After** REQ-1.1, REQ-1.2, and FMT-6 published (Nucifraga 0.5)

**Problem.** Nothing lets a program that acts for a person run or promote from another machine.

**Proposal.** Three degrees. `run` and `backfill`: with the permission `operate` of the person, so that a routine can be left allowed. `schedule`, which changes what the machine does on its own: with `administer`, so a mandate does not cover it. `promote` and `rollback`, which change production: with `promote` **and** the proof of FMT-6, signed each time by the person. MG-REQ-0191 says that there is no approval step in the runtime: this is not one, because Mergus only checks a signature that was already given, and what goes to production is still only what is in `main`.

**Accepted when**
- Without `operate`, running gets 403.
- Without the proof, or with one of another act, `promote` changes nothing.
- The same proof twice promotes once and gives the first outcome.
- The record says person, program and proof.
- A promotion of what is not in `main` is refused as today.

**Without it.** Nucifraga shows the exact command.

### REQ-1.12 Receive a set of changes as a branch to review

**Kind** N, P · **Needed for** 0.20 · **Touches** MG-REQ-0191, decision 0014 · **Used by** MER-2.2 · **After** REQ-1.1, REQ-1.2, REQ-1.7

**Problem.** Every change of a project arrives as a commit in a branch that a person reviews, and that is right. But the only way today is a file that the person applies by hand.

**Proposal.** The door receives the same set of changes as REQ-1.7 and leaves it as a commit in a new branch, with the person as author and Nucifraga named. It demands `change`. It never touches `main` nor an existing branch. If the installation has no repository to write to, it says so.

**Accepted when**
- The new branch holds exactly those changes.
- `main` and the other branches are the same.
- If the starting commit is old, it is refused and nothing is written.

**Without it.** A file to apply.

### REQ-1.13 Adopt the place for signals and the opening of an address

**Kind** N, P · **Needed for** 0.18 · **Touches** MG-REQ-1441.1, MG-REQ-1425, decision 0147 · **Used by** NTE-4, PCE-4.3 · **After** REQ-4.7, REQ-4.11

**Problem.** Mergus follows the contract of Ceyx for guests "as it is", so it cannot invent these two things. Someone has to say when it takes them.

**Proposal.** When Ceyx publishes them, adopt them beside the name of a table, load, incident and node of the map. Say also how the signals reach the screens of Mergus when they are shown inside Ceyx, where they have no network. Its own explanations keep being only its own.

**Accepted when**
- With Nucifraga off or slow, the screen is the same and as fast.
- Nothing of Nucifraga is shown as Mergus's own.
- Only the address of the configuration can be opened.

**Without it.** Signals appear only in the panel of Nucifraga.

### REQ-1.14 Read the files of the project

**Kind** N, P · **Needed for** 0.12 · **Touches** `ui/api.md` · **Used by** EXP-3.1, EXP-2.5, BLD-1.1 · **After** REQ-1.8 on one computer, REQ-1.1 on a server

**Problem.** To correct a line and keep the rest one has to read the file. The door gives the steps of a model, not the text of its files, tests or libraries, nor its commit.

**Proposal.** A route that only reads: the list of files of the project, and the text of each one with its hash and commit.

**Accepted when**
- The text is byte for byte that of the file.
- What is outside the project gives 404, and no value of a secret is ever given.

**Without it.** Nucifraga works with the files that the person attaches.

### REQ-1.15 Tests of a model with a small example

**Kind** N, P · **Needed for** 0.12 · **Touches** `quality/tests.md` · **Used by** EXP-4.2, BLD-2.1

**Problem.** The tests of today judge real data. There is none that says "with these 5 rows, this must come out". It is already among its pending decisions.

**Proposal.** Support that decision: tests with rows given and rows expected, that touch no real data, with their result also in JSON.

**Accepted when**
- A wrong model fails and names row and column.
- The result is in `review --json`.

**Without it.** Nucifraga calculates the example apart, and it does not stay in the project.

### REQ-1.16 Accept the common number of a request

**Kind** P · **Needed for** — · **Touches** `ui/api.md`, MG-REQ-0296.1 · **Used by** CNX-1.6

**Problem.** Accipiter and Ceyx accept `traceparent`, so that one question can be followed; Mergus does not.

**Proposal.** Accept it on its HTTP door and write it in its log and in the run that it starts.

**Accepted when** the same number appears in the log of every module, a malformed one is ignored, and it never decides a permission.

**Without it.** One searches module by module.

### REQ-1.17 Permissions by table and by column

**Kind** N, P · **Needed for** 0.20 · **Touches** MG-REQ-1410, MG-REQ-1440.2, decision 0082 · **Used by** MER-1.2, NTE-4.8 · **After** REQ-1.2

**Problem.** Whoever enters Mergus sees every table. So in a company with payroll or health data, only a few can be let in, and an assistant can help only them.

**Proposal.** Say, for groups that the provider gives, which tables and columns each one sees, by folder, name or mark (such as "personal"). It holds the same on the screen, in the door, in samples, in failing rows and in trials (REQ-1.7). What one may not see is said to exist only if the administrator wants it.

**Accepted when**
- Two groups see different tables with the same account of the server.
- A column that is not allowed does not appear in a sample, an error or a trial.
- Without rules, everything is as today.

**Without it.** The operation of Mergus is shown only to whoever may see everything.

### REQ-1.18 Take a failure away to repair it

**Kind** N, P · **Needed for** 0.12 · **Touches** MG-REQ-1104, `ui/api.md` · **Used by** EXP-4, BLD-1.2 · **After** REQ-1.7

**Problem.** To repair a load one has to gather by hand the code of that day, what it read, the error and some rows. A week later part of that no longer exists.

**Proposal.** For each failed run, one package that a person or an assistant can ask for: commit, configuration without secrets, versions of what it read, error, and the smallest masked sample with which it fails again. The trial of REQ-1.7 can start from it.

**Accepted when**
- Running the package fails with the same error.
- It has no secret and no personal value.
- It can be asked for as long as the record of the run is kept.

**Without it.** Nucifraga explains the error, but cannot prove that its correction repairs that case.
