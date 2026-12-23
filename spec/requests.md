# What Nucifraga asks of each module

## Purpose

List what is missing or could be better in each module, found while designing the connections. They are
proposals: each module decides. Each one is a complete sheet in `requests/`: the problem, what is asked,
how to know that it is done, and what happens without it. The list says which were sent.

**Depends on:** `connections/README.md`, `architecture/formats.md` (FMT-6).

## What they aspire to

**What a module offers today is not the limit of what is asked.** Each sheet says what the platform should
have to be the best, also if the module does not foresee it or decided otherwise: then it says so and gives
the reason. What exists today only serves not to ask for it twice, and to know where to begin. Meanwhile,
"Without it" says how Nucifraga works.

## How to read them

- **Kind.** **N**, Nucifraga needs it for something of its own; **P**, it improves the platform also without Nucifraga.
- **Needed for** is the version of Nucifraga (`roadmap.md`) that waits for it, unless it says otherwise. Without it, that version comes out with what "Without it" says.
- **After** is what has to exist before.
- The maintainer approves them. Then each one is opened as one issue in the repository of its module, with the text of its sheet (`tools/requests.py --issue <number>`), after looking there for one that already asks for it.
- The numbers that are missing were withdrawn, joined or passed to another module, and are not used again.

## Which come first

| Group | Requests |
|---|---|
| **1. So that it can be installed and used** | REQ-5.1 before all; REQ-5.8, REQ-5.9, REQ-5.10, REQ-5.11, REQ-5.15, REQ-5.17, REQ-5.18, REQ-5.19, REQ-5.20, REQ-5.21; REQ-2.9 and REQ-3.11 for the first figures |
| **2. So that it lives inside Ceyx and Mergus** | REQ-4.12, REQ-4.25 with REQ-5.22; REQ-4.6, REQ-4.7, REQ-4.1, REQ-4.2, REQ-4.3, REQ-4.14, REQ-4.20; REQ-1.8, REQ-1.9 |
| **3. So that it works as a specialist** | REQ-1.7, REQ-1.14, REQ-1.15; REQ-3.5, REQ-3.8; REQ-4.9; REQ-2.6, REQ-2.7 |
| **4. So that it does all a person does** | REQ-3.6, REQ-3.10; REQ-4.4, REQ-4.13, REQ-4.15, REQ-4.19; REQ-1.1, REQ-1.2, REQ-1.6, REQ-1.11, REQ-1.12; REQ-5.2, REQ-5.7, REQ-5.12 |
| **5. Signals and advice** | REQ-4.11, REQ-1.13, REQ-5.13; REQ-2.2, REQ-2.3; REQ-4.8 |
| **6. Order and texts** | REQ-1.4, REQ-1.10, REQ-1.16, REQ-3.9, REQ-3.12, REQ-4.10, REQ-4.21 |
| **7. So that the platform is the best** | To understand: REQ-2.4, REQ-2.10, REQ-2.11, REQ-2.12, REQ-2.13, REQ-2.14, REQ-3.13, REQ-3.14, REQ-3.15, REQ-3.16. On the screen: REQ-4.22, REQ-4.23, REQ-4.24. As a whole: REQ-5.23, REQ-5.24, REQ-5.25, REQ-5.26, REQ-5.27. In the operation: REQ-1.17, REQ-1.18 |

## The list

<!-- index -->

### Ornis (21)

| # | Request | Kind | Needed for | After | Issue |
|---|---|---|---|---|---|
| **REQ-5.1** | Let a module act for a person, with only the permission of that act | N, P | the proof, before 0.1; the rest, 0.6 and 0.14 | — | `ornis#232` |
| **REQ-5.2** | A list of functions that a program can read | N, P | 0.20 | — | `ornis#258` |
| **REQ-5.7** | Read the installation by program | N, P | 0.20 | — | `ornis#258` |
| **REQ-5.8** | Two sentences about the passkey with which one approves | N | 0.3 | — | `ornis#233` |
| **REQ-5.9** | A place outside for the seals of any module | N, P | 0.3 | — | `ornis#234` |
| **REQ-5.10** | The roles of persons in Nucifraga | N | 0.3 | — | `ornis#235` |
| **REQ-5.11** | What a module may do after a restore | N, P | 0.2 | — | `ornis#236` |
| **REQ-5.12** | Administer the installation by program, with the proof of a person | N, P | 0.20 | REQ-5.7, and FMT-6 published (Nucifraga 0.5) | `ornis#258` |
| **REQ-5.13** | Signals in its console | N, P | 0.18 | REQ-4.11 | `ornis#258` |
| **REQ-5.15** | Tell every module that an upgrade was undone | N, P | 0.2 | — | `ornis#237` |
| **REQ-5.17** | Orders to a running module about a person | N, P | 0.3 | — | `ornis#238` |
| **REQ-5.18** | A client for work without persons | N | 0.3 | REQ-3.8 for the lists of Accipiter | `ornis#239` |
| **REQ-5.19** | Add Nucifraga to an installation that already exists | N, P | 0.3 | — | `ornis#240` |
| **REQ-5.20** | The first administrator without a terminal | N | 0.3 | — | `ornis#241` |
| **REQ-5.21** | A way out to the AI model | N, P | 0.7 | — | `ornis#242` |
| **REQ-5.22** | Connect Nucifraga with Ceyx on installing | N, P | 0.13 the door for programs; 0.14 the rest | REQ-4.12 | `ornis#258` |
| **REQ-5.23** | Know what has just happened, in all the platform | N, P | 0.16 | — | `ornis#258` |
| **REQ-5.24** | Leave all the platform in only reading | P | 0.20 | — | `ornis#258` |
| **REQ-5.25** | A twin of the installation to rehearse | N, P | 0.20 | — | `ornis#258` |
| **REQ-5.26** | The whole story of an act | P | 0.21 | REQ-1.16, REQ-4.21 | `ornis#258` |
| **REQ-5.27** | A client to change while the person is away, within a mandate | N | 0.14 the second point; 0.19 the first | REQ-5.1 | `ornis#258` |

### Accipiter (11)

| # | Request | Kind | Needed for | After | Issue |
|---|---|---|---|---|---|
| **REQ-3.5** | See the figures of a draft before proposing it | N, P | 0.12 | what RDM-5.32 of Ceyx asks | `accipiter#505` |
| **REQ-3.6** | Demand the proof of a person in its greatest acts | N, P | 0.20 | FMT-6 is published (Nucifraga 0.5) | `accipiter#505` |
| **REQ-3.8** | A lane apart for the assistant | N, P | its 0.9.0, when lanes arrive | — | `accipiter#505` |
| **REQ-3.9** | Correct two texts | P | — | — | `accipiter#505` |
| **REQ-3.10** | Repeat an act of administration without doing it twice | N, P | 0.20 | — | `accipiter#505` |
| **REQ-3.11** | Three facts more in the catalog | N, P | 0.6 the first two, 0.17 the third | — | `accipiter#501` |
| **REQ-3.12** | A name for each of its things | N, P | 0.21 | — | `accipiter#505` |
| **REQ-3.13** | Break down a change beside the data | N, P | 0.9, not urgent | REQ-2.7; better with REQ-2.10 | `accipiter#505` |
| **REQ-3.14** | What changed between two publications | N, P | 0.9, not urgent | — | `accipiter#505` |
| **REQ-3.15** | What is used and what is not | N, P | 0.17 | — | `accipiter#505` |
| **REQ-3.16** | What is usual, already calculated | N, P | 0.18 | REQ-2.12 to leave out known events | `accipiter#505` |

### Ceyx (21)

| # | Request | Kind | Needed for | After | Issue |
|---|---|---|---|---|---|
| **REQ-4.1** | Tell the side panel what the person is looking at | N, P | 0.14 | — | `ceyx#828` |
| **REQ-4.2** | Draw a chart of an answer | N, P | 0.14 | — | `ceyx#828` |
| **REQ-4.3** | An address for each place where a person finishes something | N, P | 0.13 | — | `ceyx#828` |
| **REQ-4.4** | Publish and administer for a person, with their signature | N, P | 0.20 | FMT-6 is published (Nucifraga 0.5) | `ceyx#828` |
| **REQ-4.6** | Tell who the person is, without doubt | N | 0.14 | — | `ceyx#828` |
| **REQ-4.7** | Let a guest open its own address | N, P | 0.14 | — | `ceyx#828` |
| **REQ-4.8** | How many times each dashboard is opened | N, P | 0.17 | — | `ceyx#828` |
| **REQ-4.9** | Edit the model without losing what people wrote | N, P | 0.12, not urgent | — | `ceyx#828` |
| **REQ-4.10** | Correct two places of its texts | P | — | — | `ceyx#828` |
| **REQ-4.11** | A place for the signals of a guest | N, P | 0.18 | REQ-4.1 | `ceyx#828` |
| **REQ-4.12** | What is missing so that somebody sees a module inside Ceyx | N, P | 0.13 the door for programs; 0.14 the permission | — | `ceyx#828` |
| **REQ-4.13** | Screens to operate Accipiter | P | 0.20 | Accipiter 0.12 | `ceyx#828` |
| **REQ-4.14** | Rename, tag and set preferences by program | N, P | 0.14 | — | `ceyx#828` |
| **REQ-4.15** | Read the administration by program | N, P | 0.20 | — | `ceyx#828` |
| **REQ-4.19** | Alerts and subscriptions also by program | N, P | 0.20 | — | `ceyx#828` |
| **REQ-4.20** | Let a program know what became of its proposal | N, P | 0.13 | — | `ceyx#828` |
| **REQ-4.21** | Pass the common number of a request to the guests | P | — | — | `ceyx#828` |
| **REQ-4.22** | One search and one tray for all the platform | N, P | 0.20 | REQ-3.12, REQ-5.23 | `ceyx#828` |
| **REQ-4.23** | Work with the assistant on the same draft | N, P | 0.14, not urgent | — | `ceyx#828` |
| **REQ-4.24** | Point and ask | N, P | 0.14, not urgent | REQ-4.1 | `ceyx#828` |
| **REQ-4.25** | Check a draft without one token for two modules | N, P | 0.13 | REQ-4.12 | `ceyx#828` |

### Mergus (16)

| # | Request | Kind | Needed for | After | Issue |
|---|---|---|---|---|---|
| **REQ-1.1** | Read Mergus from another machine, for a person, by a program | N, P | 0.19, better in 0.11 | — | `mergus#906` |
| **REQ-1.2** | Permissions of each person in that server | N, P | with REQ-1.1 | — | `mergus#906` |
| **REQ-1.4** | Say which metrics a change of a table affects | P | — | — | `mergus#906` |
| **REQ-1.6** | Administer from the door, not only by command | N, P | 0.20 | REQ-1.2, and FMT-6 published (Nucifraga 0.5) | `mergus#906` |
| **REQ-1.7** | Try a set of changes without touching anything | N, P | 0.12 | REQ-1.8 on one computer, REQ-1.1 on a server | `mergus#906` |
| **REQ-1.8** | Let another program in on one computer | N | 0.11 | — | `mergus#906` |
| **REQ-1.9** | Prove to a guest who is asking | N, P | its 1.2 | — | `mergus#906` |
| **REQ-1.10** | Correct what its texts say of this module | P | — | — | `mergus#906` |
| **REQ-1.11** | Run and promote from the door | N, P | 0.19 | REQ-1.1, REQ-1.2, and FMT-6 published (Nucifraga 0.5) | `mergus#906` |
| **REQ-1.12** | Receive a set of changes as a branch to review | N, P | 0.20 | REQ-1.1, REQ-1.2, REQ-1.7 | `mergus#906` |
| **REQ-1.13** | Adopt the place for signals and the opening of an address | N, P | 0.18 | REQ-4.7, REQ-4.11 | `mergus#906` |
| **REQ-1.14** | Read the files of the project | N, P | 0.12 | REQ-1.8 on one computer, REQ-1.1 on a server | `mergus#906` |
| **REQ-1.15** | Tests of a model with a small example | N, P | 0.12 | — | `mergus#906` |
| **REQ-1.16** | Accept the common number of a request | P | — | — | `mergus#906` |
| **REQ-1.17** | Permissions by table and by column | N, P | 0.20 | REQ-1.2 | `mergus#906` |
| **REQ-1.18** | Take a failure away to repair it | N, P | 0.12 | REQ-1.7 | `mergus#906` |

### Menura (11)

| # | Request | Kind | Needed for | After | Issue |
|---|---|---|---|---|---|
| **REQ-2.2** | Tell exactly how two metrics differ | N, P | 0.18 | — | `menura#1017` |
| **REQ-2.3** | Say if higher is better | N, P | 0.17 | — | `menura#1017` |
| **REQ-2.4** | Parameters, to answer "what if" | N, P | after Nucifraga 1.0 | — | `menura#1017` |
| **REQ-2.6** | An explanation of a figure for the person who asked | N, P | 0.8, not urgent | — | `menura#1017` |
| **REQ-2.7** | Subtotals also without writing SQL | N, P | 0.9, not urgent | — | `menura#1017` |
| **REQ-2.9** | Say if a metric can be added | N, P | 0.6 | — | `menura#1008` |
| **REQ-2.10** | The tree of a metric: what moves it | N, P | 0.9, not urgent | — | `menura#1017` |
| **REQ-2.11** | Goals | N, P | 0.17 | REQ-2.3 | `menura#1017` |
| **REQ-2.12** | What happened in the business | N, P | 0.9, not urgent | — | `menura#1017` |
| **REQ-2.13** | Questions with their approved answer | N, P | 0.8 | — | `menura#1017` |
| **REQ-2.14** | Tests of a metric | N, P | 0.12 | — | `menura#1017` |

<!-- end of index -->

## Answers of the modules

Read on 2026-12-23. Each module has its answer, whole, in its issue. **The 80 are accepted,
many with changes that make them safer. None was refused.** The versions are those that each module plans.

| Module | Answer | What changes here |
|---|---|---|
| Ornis, first 11 | Accepted. The fields are in C6 1.2, still a draft | Two clients (IDN-3.6), one token for each module (IDN-3.7), persons in a file (DEL-4.1), the page to sign a restore (STO-4.3) |
| Ceyx, 21 | Accepted, 12 with changes; versions 0.15 to 0.21 | The proof does not name Nucifraga (FMT-6.1); two tokens to check a draft (IDN-3.7) |
| Mergus, 16 | Accepted, 10 with changes; versions 0.10 to 1.4 | What the statement of Mergus alone proves (IDN-2.6). Running a schedule asks for `administer` |
| Accipiter, 1 and 10 | Accepted, 7 with changes; versions 0.8 to 0.12. REQ-3.13 and REQ-3.16 after its 1.0 | Its condition for the proof is answered in FMT-6.5: the keys cannot be invented by Nucifraga |
| Ornis, last 10 | Accepted, 7 with changes; C6 1.3, and its 0.6 to 1.2. Its places wait for the maintainer | Clients to prepare and for mandates (IDN-3.6, IDN-3.8); the gravest acts end on a page of `ornis` (ORN-1) |
| Menura, 1 and 10 | Accepted, 9 with changes; versions 1.8 to 1.11, the last ones tentative | Goals and events are tables, so they change without a release of the model; an influence is never a formula |

## One that already exists

Lasting notices in Ceyx for every module were already asked by `ornis` (OPEN-4). No new issue is opened.
With the approval of the maintainer, a comment is added there: that a module can create and close a notice
**for one person**; that "a change awaits your approval" is one of its kinds; and that its button opens the
address of that module (REQ-4.7). Without it, Nucifraga has its own tray.

## Withdrawn

| Was | Why |
|---|---|
| REQ-1.3, notice of publications of Mergus | Better for all the modules at once: REQ-5.23 |
| REQ-2.7, second half: how much each segment contributes | It is a calculation over the data, so of Accipiter: REQ-3.13 |
| REQ-3.1, test of the token | It is the same test as REQ-5.1 |
| REQ-3.2, subtotals in Accipiter | What Menura adds arrives by itself (RDM-5.3 of Accipiter) |
| REQ-3.3, a stream of new data | Better for all the modules at once: REQ-5.23 |
| REQ-4.5, notices | It exists as OPEN-4 |
| REQ-5.3, common names | The form is of Ceyx, and only Accipiter lacks it: REQ-3.12 |
| REQ-5.4, common number of a request | REQ-1.16 and REQ-4.21 in each module, and REQ-5.26 to use it |
| REQ-5.5, a switch of only reading | It returns, complete, as REQ-5.24 |
| REQ-5.6, common form of the proof | It is of Nucifraga to publish it: FMT-6 |
