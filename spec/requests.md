# What Nucifraga asks of each module

## Purpose

List what is missing or could be better in each module, found while designing the connections. They are
proposals: each module decides. Each one is a complete sheet in `requests/`: the problem, what is asked,
how to know that it is done, and what happens without it. **None has been sent.**

**Depends on:** `connections/README.md`, `architecture/formats.md` (FMT-6).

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
| **2. So that it lives inside Ceyx and Mergus** | REQ-4.12 with REQ-5.22; REQ-4.6, REQ-4.7, REQ-4.1, REQ-4.2, REQ-4.3, REQ-4.14, REQ-4.20; REQ-1.8, REQ-1.9 |
| **3. So that it works as a specialist** | REQ-1.7, REQ-1.14, REQ-1.15; REQ-3.5, REQ-3.8; REQ-4.9; REQ-2.6, REQ-2.7 |
| **4. So that it does all a person does** | REQ-3.6, REQ-3.10; REQ-4.4, REQ-4.13, REQ-4.15, REQ-4.19; REQ-1.1, REQ-1.2, REQ-1.6, REQ-1.11, REQ-1.12; REQ-5.2, REQ-5.7, REQ-5.12 |
| **5. Signals and advice** | REQ-4.11, REQ-1.13, REQ-5.13; REQ-2.2, REQ-2.3; REQ-4.8 |
| **6. Order and texts** | REQ-1.4, REQ-1.10, REQ-1.16, REQ-2.4, REQ-3.9, REQ-3.12, REQ-4.10, REQ-4.21 |

## The list

<!-- index -->

### Ornis (16)

| # | Request | Kind | Needed for | After |
|---|---|---|---|---|
| **REQ-5.1** | Prove that Nucifraga can act for a person | N | before 0.1; the first of all | — |
| **REQ-5.2** | A list of functions that a program can read | N, P | 0.20 | — |
| **REQ-5.7** | Read the installation by program | N, P | 0.20 | — |
| **REQ-5.8** | Two sentences about the passkey with which one approves | N | 0.3 | — |
| **REQ-5.9** | A place outside for the seals of any module | N, P | 0.3 | — |
| **REQ-5.10** | The roles of persons in Nucifraga | N | 0.3 | — |
| **REQ-5.11** | What a module may do after a restore | N, P | 0.2 | — |
| **REQ-5.12** | Administer the installation by program, with the proof of a person | N, P | 0.20 | REQ-5.7, and FMT-6 published (Nucifraga 0.5) |
| **REQ-5.13** | Signals in its console | N, P | 0.18 | REQ-4.11 |
| **REQ-5.15** | Tell every module that an upgrade was undone | N, P | 0.2 | — |
| **REQ-5.17** | Orders to a running module about a person | N, P | 0.3 | — |
| **REQ-5.18** | A client for work without persons | N | 0.3 | REQ-3.8 for the lists of Accipiter |
| **REQ-5.19** | Add Nucifraga to an installation that already exists | N, P | 0.3 | — |
| **REQ-5.20** | The first administrator without a terminal | N | 0.3 | — |
| **REQ-5.21** | A way out to the AI model | N, P | 0.7 | — |
| **REQ-5.22** | Connect Nucifraga with Ceyx on installing | N, P | 0.13 the door for programs; 0.14 the rest | REQ-4.12 |

### Accipiter (7)

| # | Request | Kind | Needed for | After |
|---|---|---|---|---|
| **REQ-3.5** | See the figures of a draft before proposing it | N, P | 0.12 | what RDM-5.32 of Ceyx asks |
| **REQ-3.6** | Demand the proof of a person in its greatest acts | N, P | 0.20 | FMT-6 is published (Nucifraga 0.5) |
| **REQ-3.8** | A lane apart for the assistant | N, P | its 0.9.0, when lanes arrive | — |
| **REQ-3.9** | Correct two texts | P | — | — |
| **REQ-3.10** | Repeat an act of administration without doing it twice | N, P | 0.20 | — |
| **REQ-3.11** | Three facts more in the catalog | N, P | 0.6 the first two, 0.17 the third | — |
| **REQ-3.12** | A name for each of its things | N, P | 0.21 | — |

### Ceyx (17)

| # | Request | Kind | Needed for | After |
|---|---|---|---|---|
| **REQ-4.1** | Tell the side panel what the person is looking at | N, P | 0.14 | — |
| **REQ-4.2** | Draw a chart of an answer | N, P | 0.14 | — |
| **REQ-4.3** | An address for each place where a person finishes something | N, P | 0.13 | — |
| **REQ-4.4** | Publish and administer for a person, with their signature | N, P | 0.20 | FMT-6 is published (Nucifraga 0.5) |
| **REQ-4.6** | Tell who the person is, without doubt | N | 0.14 | — |
| **REQ-4.7** | Let a guest open its own address | N, P | 0.14 | — |
| **REQ-4.8** | How many times each dashboard is opened | N, P | 0.17 | — |
| **REQ-4.9** | Edit the model without losing what people wrote | N, P | 0.12, not urgent | — |
| **REQ-4.10** | Correct two places of its texts | P | — | — |
| **REQ-4.11** | A place for the signals of a guest | N, P | 0.18 | REQ-4.1 |
| **REQ-4.12** | What is missing so that somebody sees a module inside Ceyx | N, P | 0.13 the door for programs; 0.14 the permission | — |
| **REQ-4.13** | Screens to operate Accipiter | P | 0.20 | Accipiter 0.12 |
| **REQ-4.14** | Rename, tag and set preferences by program | N, P | 0.14 | — |
| **REQ-4.15** | Read the administration by program | N, P | 0.20 | — |
| **REQ-4.19** | Alerts and subscriptions also by program | N, P | 0.20 | — |
| **REQ-4.20** | Let a program know what became of its proposal | N, P | 0.13 | — |
| **REQ-4.21** | Pass the common number of a request to the guests | P | — | — |

### Mergus (14)

| # | Request | Kind | Needed for | After |
|---|---|---|---|---|
| **REQ-1.1** | Read Mergus from another machine, for a person, by a program | N, P | 0.19, better in 0.11 | — |
| **REQ-1.2** | Permissions of each person in that server | N, P | with REQ-1.1 | — |
| **REQ-1.4** | Say which metrics a change of a table affects | P | — | — |
| **REQ-1.6** | Administer from the door, not only by command | N, P | 0.20 | REQ-1.2, and FMT-6 published (Nucifraga 0.5) |
| **REQ-1.7** | Try a set of changes without touching anything | N, P | 0.12 | REQ-1.8 on one computer, REQ-1.1 on a server |
| **REQ-1.8** | Let another program in on one computer | N | 0.11 | — |
| **REQ-1.9** | Prove to a guest who is asking | N, P | its 1.2 | — |
| **REQ-1.10** | Correct what its texts say of this module | P | — | — |
| **REQ-1.11** | Run and promote from the door | N, P | 0.19 | REQ-1.1, REQ-1.2, and FMT-6 published (Nucifraga 0.5) |
| **REQ-1.12** | Receive a set of changes as a branch to review | N, P | 0.20 | REQ-1.1, REQ-1.2, REQ-1.7 |
| **REQ-1.13** | Adopt the place for signals and the opening of an address | N, P | 0.18 | REQ-4.7, REQ-4.11 |
| **REQ-1.14** | Read the files of the project | N, P | 0.12 | REQ-1.8 on one computer, REQ-1.1 on a server |
| **REQ-1.15** | Tests of a model with a small example | N, P | 0.12 | — |
| **REQ-1.16** | Accept the common number of a request | P | — | — |

### Menura (6)

| # | Request | Kind | Needed for | After |
|---|---|---|---|---|
| **REQ-2.2** | Tell that two metrics are the same calculation | N, P | 0.18 | — |
| **REQ-2.3** | Say if higher is better | N, P | 0.17 | — |
| **REQ-2.4** | A place on the roadmap for the parameters of a query | N, P | after Nucifraga 1.0 | — |
| **REQ-2.6** | An explanation of a figure for the person who asked | N, P | 0.8, not urgent | — |
| **REQ-2.7** | Subtotals also without writing SQL | N, P | 0.9, not urgent | — |
| **REQ-2.9** | Say if a metric can be added | N, P | 0.6 | — |

<!-- end of index -->

## One that already exists

Lasting notices in Ceyx for every module were already asked by `ornis` (OPEN-4). No new issue is opened.
With the approval of the maintainer, a comment is added there: that a module can create and close a notice
**for one person**; that "a change awaits your approval" is one of its kinds; and that its button opens the
address of that module (REQ-4.7). Without it, Nucifraga has its own tray.

## Withdrawn

| Was | Why |
|---|---|
| REQ-1.3, notice of publications of Mergus | What was last published can already be read, and it is the documented way |
| REQ-2.7, second half: how much each segment contributes | Nucifraga already calculates it (CAL-2); Menura decided not to calculate over results |
| REQ-3.1, test of the token | It is the same test as REQ-5.1 |
| REQ-3.2, subtotals in Accipiter | What Menura adds arrives by itself (RDM-5.3 of Accipiter) |
| REQ-3.3, a stream of new data | Asking at intervals already works, and nothing depends on it |
| REQ-4.5, notices | It exists as OPEN-4 |
| REQ-5.3, common names | The form is of Ceyx, and only Accipiter lacks it: REQ-3.12 |
| REQ-5.4, common number of a request | It is of each module: REQ-1.16 and REQ-4.21 |
| REQ-5.5, a switch of only reading for all the platform | No module has that mode, so it would be a piece of work in five modules without anybody having asked for it. "Pause" exists |
| REQ-5.6, common form of the proof | It is of Nucifraga to publish it: FMT-6 |
