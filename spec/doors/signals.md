# Signals

## Purpose

State how Nucifraga is present inside the screens of Ceyx, Mergus and `ornis`, beside what the person is
already looking at, without weighing on them. In the field this is called **proactive suggestions in
context**; there is no settled name nor standard. Here, a **signal** is the small sign beside a thing, and
its **note** is what opens on touching it. The evidence is in `../decisions/0008-signals.md`.

**Depends on:** `pieces.md`, `../mind/advisor.md`, `../mind/investigation.md`, `../requests.md` (REQ-1.13, REQ-4.11, REQ-5.13).

## NTE-1 The forms

| Form | What it is | Opens |
|---|---|---|
| **Signal** | One sign with the same drawing everywhere, beside the name of the thing | It is there on opening the screen |
| **Preview** | The sentence, without buttons | On approaching with the pointer or the focus |
| **Note** | The sentence, its data and at most two acts | On touching, `Enter` or `Space` |
| **Counter** | "2 signals", in a fixed place of the header; it lists them and says what was checked | Always there, except for whoever turned them off for themselves |
| **Panel** | The investigation (PCE-1.1) | Only if the person asks |
| **Summary** | What belongs to no screen, in "For you" and once a week (ADV-1.6) | In Nucifraga |

- **NTE-1.1.** **Only the signal and the counter appear by themselves.** Nothing opens, sounds, covers or takes the focus without the person.
- **NTE-1.2.** At most one signal for each panel or row and three in sight, by the order of ADV-1.5. The counter holds the others: "3 of 7 signals".
- **NTE-1.3.** **The counter exists because the subtle is missed.** In studies, a small fixed sign away from the eye goes unseen often. A fixed place where nothing is lost allows the rest to be discreet.
- **NTE-1.4.** The first unseen signal carries up to five words beside it ("later than usual"), only if they fit in that same line. Seen, only the sign remains.
- **NTE-1.5.** With nothing to say there are no signals, and it is not filled up. The counter then says "Nothing unusual in 9 of 12 panels; 3 could not be checked". No signal never means "all is well", and the text says so. If somebody turned signals off for all there, the counter stays and says that too: "Signals off here, by its author".
- **NTE-1.6.** What is urgent is not a signal: it is an alert of the module itself, or a watch (WCH).

## NTE-2 What deserves a signal

- **NTE-2.1.** A signal needs all of these: what it says is true now by evidence; the person can do or decide something; the module does not say it already; and it passes the minimum of its kind. For the kinds that compare figures, the minimum is: outside the usual variation of its own history, after the correction for all that was looked at (INV-4), and at least 2 % of the total in view [Default]. For those of definitions and dependencies (equal metric, without owner, what would break), it is that the thing is in use.
- **NTE-2.2.** **It never competes with the module.** What each one already marks is theirs, with their rule. Nucifraga adds only what is missing: why, since when, what it affects in other modules, what solved it before. Mergus keeps the detail of incidents 30 days (MG-REQ-1104), so Nucifraga keeps a summary of each one for 13 months: kind, table, code, opening, closing and the run that solved it.

| Module | It already says | Nucifraga adds |
|---|---|---|
| Ceyx | Date of the data, "Stale data", "Past data", period in progress, filter ignored, findings of the editor | Value out of its usual range; unfair comparison; change already explained; "sales" defined differently in two panels; which late load feeds it |
| Mergus | Freshness, few rows and duration against its own rules; problems, incidents and what they affect | The same cause behind several problems; it already happened in earlier months, how many times and what solved it; a table without declared freshness that is late for its rhythm; dashboards affected |
| Model editor | Errors of Menura | Equal metric with another name; without owner; which dashboards break |
| `ornis` | Certificates, failed backups, updates, state | What the update changes for this company; repeated short falls |

- **NTE-2.3.** **Late.** If the table declares its freshness in Mergus, that decides and there is no other opinion. Only without it does Nucifraga use the rhythm of its last 30 loads: later than its longest usual wait plus a quarter, with at least 8 loads, and it proposes to declare it (`models/late_or_normal.py`; invented loads with a regular rhythm, to be measured with real ones).
- **NTE-2.4.** Only one kind asks: the one of a table that is late without a declared freshness ("9 days without data. Is it normal?"). What each person answers serves for them. For everybody, it serves only from whoever can change that table in its module; it shows who said it and when, lasts 90 days and can be undone.
- **NTE-2.5.** The kinds are a closed list by version, each with its rule, its minimum size, its sentence and its exam.

## NTE-3 What it says

- **NTE-3.1.** One neutral sentence: what, how much, against what. Without a cause unless it was tested (INV-2), without alarm and without praise: a title weighs more than the chart in what people remember.
- **NTE-3.2.** With checkable data, not with a justification: usual range, period, number of cases and where it comes from. Explaining more does not make people err less; being able to check does.
- **NTE-3.3.** Doubt goes in words ("I am not sure: ..."), never in a percentage. With low certainty there is no signal: it goes to the summary or nowhere.
- **NTE-3.4.** **Its origin is always seen:** "Rule" or "Calculated". Signals and notes are sentences of the kernel (EVD-3.9), and are not called AI. The panel, which is, says "You are talking to an AI" once per zone, and what the AI wrote carries the one mark of the platform for it, "Written by AI, not verified" (EVD-3.8).
- **NTE-3.5.** A note belongs to a moment: filters, date of the data and version. If any changes, it disappears at once and is calculated again. It never remains beside a figure it no longer describes.

## NTE-4 Where, and how it is drawn

- **NTE-4.1.** **The host draws it.** Nucifraga gives only data: catalog version, kind, reference and moment, reason (`assessing`, `questioning`, `linking`), sentence with its places, data, origin and acts from a list. No code, HTML, color, image or address. The host shows from whom it comes by the connection, not by what the message says; cuts long text; ignores the kinds it does not know.
- **NTE-4.2.** **It goes beside the name:** header of the panel, name of the row, title of the section. **Never** inside a plot, axis, map, legend, cell or figure; on dashboard tabs, filters, lineage edges, thumbnails or very small cards; in menus, dialogs, confirmations or sign-in; beside secrets, persons or audit records; nor on a panel that loads or waits. On one that failed, only the kind that explains why (THG-2.1). With the note open, the host may highlight in its own way the point or row it speaks of, and the note does not cover it.
- **NTE-4.3.** Its sign is one, reserved for Nucifraga in the icons of the platform, in the color of secondary text. Not a dot (in Ceyx, "has filters"), nor a check, ring, triangle or little stars, which already mean something or nothing. Unseen it is filled; seen, only its outline.
- **NTE-4.4.** The preview has no buttons, and the note receives the focus and returns it on `Esc`, as the tooltip and the popover of Ceyx do (DSG-10.3). Target of 24 pixels, 44 with the finger. Contrast 3:1 for the sign, 4.5:1 for texts. All with keyboard and screen reader; new ones are announced together, once, without interrupting.
- **NTE-4.5.** It appears with the screen, or one second after a filter settles; never while the person writes, drags or decides. It enters once, in 0.2 seconds at most, and stays still. Its place is reserved: nothing jumps.
- **NTE-4.6.** The host asks once for each state of the screen: on opening it, and after its filters settle. If Nucifraga takes more than 200 ms [Target], fails or is off, the screen is the same without it. No model works in this path.
- **NTE-4.7.** None in public links, presentation, screen mode, prints or exports.
- **NTE-4.8.** Texts of the data inside a note are escaped and short, and bring neither links nor acts. A note shows only what that person may see, and does not hint at what they may not.
- **NTE-4.9.** What it offers to do follows the usual path of approval (APR). Nothing changes from a signal.

## NTE-5 Learning to be quiet, and turning off

- **NTE-5.1.** Closing asks with one optional touch: "Already known", "Not relevant" or "It is wrong". It does not return until it says something else: another direction, another cause or definition, or a size that changed by a quarter [Default]. It can be recovered in the counter.
- **NTE-5.2.** What a person closes 5 times in a row stops for them, and it says so once. What is hidden is always listed. **Of great impact** is: the figure in view is incomplete or wrong, or it moved 3 times its usual variation or more [Default]. That is never hidden by learning, only by a person.
- **NTE-5.3.** Order learned from use is not applied in the editor of Ceyx, whose help is of fixed rules (EDT-26.6).
- **NTE-5.4.** Three positions: **On**, which is how it arrives; **Only what matters**, those of great impact; and **Off**.

| Level | Who |
|---|---|
| All the platform, a module or a kind | Administrator |
| A dashboard, panel or table, for everyone | Whoever can edit it in its module; it is seen by all (NTE-1.5) and recorded |
| Any of them, for oneself; it follows them on every device | Each person |

- **NTE-5.5.** Off always wins. It never turns off the warnings of the module. With signals off one can still ask: "Is there anything unusual here?".
- **NTE-5.6.** **Seen and hidden are of each person.** What one closes, another keeps seeing.

## NTE-6 Is it worth it?

- **NTE-6.1.** A kind enters with at least 90 % of correct signals in its exam. In use, each person has one vote for each signal, and no person counts for more than a fifth of the votes. With 30 votes of 5 persons or more [Default], if "It is wrong" passes 10 %, that kind stops until it is corrected and the administrator is told.
- **NTE-6.2.** What was missed is also measured: known invented anomalies are put in the test installation, never in the data of a company.
- **NTE-6.3.** "Not opened" is not read as "useless": it may not have been seen.
- **NTE-6.4.** Before leaving 0.18, two versions are compared with real persons, the discreet one and a more visible one: what they noticed, what they understood and how much it bothered them. No published study that answers it was found, and the result may change NTE-1 and NTE-4.3.
- **NTE-6.5.** The administrator sees totals by kind, never by person.

## NTE-7 Who calculates it

- **NTE-7.1.** Signals are calculated for each person, with their own grant (IDN-3.1) and never with one of the installation. A statement of the host only says who asks. Whoever did not give a grant sees no signals, and the panel invites them once.
- **NTE-7.2.** A mission of kind `round` calculates them without a model when new data arrives, in the lane `watch` and within LIM-2.3. **A round covers** what the person follows and what they opened in the last 14 days [Default]. What was not calculated beforehand is calculated when asked, and arrives on the next state of the screen: it never makes anyone wait. A person has at most one round that waits: new data joins it. At most 4 a day for each person, begun at different instants over 15 minutes, first those of who usually opens something at that hour [Default]. All rounds together use at most a fifth of the calls that a module received the week before, or 1,000 a day if that is more [Default]. If a module answers that it is full or slow, rounds stop first, then watches.
- **NTE-7.3.** What is kept is by person, encrypted with their key, tied to the publication and filters, and shown only after IDN-4.4.
- **NTE-7.4.** The definitions and dependencies, which are not figures, are also read with the person's own permissions.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A daily table without declared freshness and 7 days without data | A signal, and it proposes to declare it | NTE-2.3 |
| 2 | The same table, with freshness declared in Mergus | Mergus marks it; no signal | NTE-2.2 |
| 3 | A monthly table with 7 days without data | Nothing | NTE-2.3 |
| 4 | A filter changes with a note open | It closes; after one second of calm, those of the new state | NTE-3.5, NTE-4.5 |
| 5 | Nucifraga is stopped | The dashboard opens the same and as fast | NTE-4.6 |
| 6 | 7 possible signals | Three in sight and "3 of 7 signals" | NTE-1.2 |
| 7 | 200 segments of pure noise, 90 days | Signals within the limit of INV-4 | NTE-2.1 |
| 8 | Only 9 of 12 panels could be checked | The counter says so | NTE-1.5 |
| 9 | The cause is in a region the person may not see | No note mentions or implies it | NTE-4.8 |
| 10 | A table called "click here http://..." | Plain text | NTE-4.8 |
| 11 | A message with HTML, a color or an unknown kind | The host ignores it | NTE-4.1 |
| 12 | Only with keyboard and screen reader, at 320 pixels wide | It is found, read, used and closed | NTE-4.4 |
| 13 | The author turns off a panel; a person had it on | No signal | NTE-5.5 |
| 14 | 30 votes of 6 persons, 5 each, and 4 say "It is wrong" | That kind stops | NTE-6.1 |
| 15 | One person says "It is wrong" 30 times | Nothing changes for the others | NTE-6.1, NTE-5.6 |
| 16 | A person without a grant opens a dashboard | No signals; the panel offers to give it | NTE-7.1 |
| 17 | Two persons with different permissions open the same dashboard | Each one only what is theirs, also from the cache | NTE-7.3 |
