# Requests to Accipiter

What is said of Accipiter was checked against its specification of 2026-12-23. How to read it: `../requests.md`.

### REQ-3.5 See the figures of a draft before proposing it

**Kind** N, P · **Needed for** 0.12 · **Touches** ADM-4.4, decision 0018; RDM-5.32 of Ceyx · **Used by** APR-3.1 · **After** what RDM-5.32 of Ceyx asks

**Problem.** A draft of the model is only validated on registering it, as administrator; Ceyx already asks to validate without registering (its RDM-5.32). Nor then can the author see what figure it would give: the rehearsal of the administrator shows differences and, on purpose, no values.

**Proposal.** Run a question with an unregistered draft, **always under the access and row rules of the model in force**. A draft that changes access or sources is refused. A scope of its own, a limit of size, no cache, and a receipt marked as draft.

**Accepted when**
- Nobody sees with a draft a row or field that they do not see today.
- Nothing is registered.
- The receipt says "draft" and carries its hash.
- Without the scope, it is refused.

**Without it.** The administrator does the rehearsal, which shows differences and not values.

### REQ-3.6 Demand the proof of a person in its greatest acts

**Kind** N, P · **Needed for** 0.20 · **Touches** ADM-3.4, IDN-8.2, `accipiter admin` · **Used by** CAP-4.3, IDN-3.6 · **After** FMT-6 is published (Nucifraga 0.5)

**Problem.** Approving, activating, withdrawing and returning a model, and creating or withdrawing keys, depend only on the token. If Nucifraga were compromised, it could use that of an administrator.

**Proposal.** A list by issuer of the clients that must bring the proof of FMT-6 for those 6 functions. It is an exception to IDN-8.2 ("the actor must not influence authorization") that only demands more, never gives more. Say how it adds to `require_second_approver`.

**Accepted when**
- A listed client without the proof is refused and nothing changes.
- The same proof twice gives the first outcome.
- `accipiter admin`, used by a person, works as today.
- The record keeps the hash of the proof.

**Without it.** Those 6 functions are explained with their command, and the person runs it.

### REQ-3.8 A lane apart for the assistant

**Kind** N, P · **Needed for** its 0.9.0, when lanes arrive · **Touches** LIM-2.2, IDN-8.3 · **Used by** LIM-2.3

**Problem.** What Nucifraga asks for a person would go in the lane of the screens and compete with the dashboards. The actor of the token is not enough to tell them apart, because Ceyx has one too.

**Proposal.** A list by issuer, `agent_clients`, as `machine_clients` is. What comes from them, and is neither administration nor a job, goes to the lane `agents` instead of `screen`. Declare both lists as bindings in its release sheet, so that `ornis` can write them (REQ-5.18).

**Accepted when**
- A listed client goes to `agents`; Ceyx stays in `screen`.
- The lane changes no permission.

**Without it.** Nucifraga limits itself.

### REQ-3.9 Correct two texts

**Kind** P · **Needed for** — · **Touches** `doors/mcp.md`, `01-vision.md`

**Problem.** Both say that Nucifraga enters by the door for agents (MCP).

**Proposal.** Correct them: it enters by the HTTP door, because it needs whole results.

**Accepted when** no text says that Nucifraga uses the MCP door.

**Without it.** Two texts of the platform disagree.

### REQ-3.10 Repeat an act of administration without doing it twice

**Kind** N, P · **Needed for** 0.20 · **Touches** API-3.2 and the changes of its administration · **Used by** RUN-3.1, RUN-3.8

**Problem.** `Idempotency-Key` exists only for questions. Registering a model is already safe to repeat. But if the answer to a reload, purge, acknowledgement or drain is lost, nobody knows whether to repeat it.

**Proposal.** Accept `Idempotency-Key` in those changes, and `If-Match` in the plan of what is prepared beforehand.

**Accepted when**
- The same key twice gives one effect and the same answer.
- The same key with another body is refused.
- An outdated plan is refused.

**Without it.** Nucifraga treats each of them as of high risk.

### REQ-3.11 Four facts more in the catalog

**Kind** N, P · **Needed for** 0.6 the first three, 0.17 the last · **Touches** `contracts/catalog.md`, AUD-4.5 to AUD-4.9, DIS-1.5 · **Used by** PRV-3.1, CAL-1.4, ADV-1.2

**Problem.** The catalog lists its keys one by one, so what Menura adds does not arrive by itself. And Accipiter already calculates for its record which fields are personal, but does not tell whoever asks. DIS-1.5 says that it only passes on what the model declares: the personal mark would be an exception, because it is calculated.

**Proposal.** Give for each field whether it is personal, as it calculates it for its record, and whether it is searched by value at that moment (DIS-9.1, DIS-9.2a); and for each metric whether it adds (REQ-2.9) and whether higher is better (REQ-2.3).

**Accepted when**
- A field calculated from a personal column is marked; if it cannot be known, it is marked too.
- A field that its administrator declared for the search by value and is left out says that it is not searched, without the reason.
- The other two appear as Menura gives them, and are missing if it does not.

**Without it.** Nucifraga treats every text of the data as personal, and does not send it to an outside model.

### REQ-3.12 A name for each of its things

**Kind** N, P · **Needed for** 0.21 · **Touches** its receipts, versions of model, publications, jobs and alarms; CON-25.1 of Ceyx · **Used by** THG, MAP

**Problem.** Ceyx and Mergus name their things as `ornis:<module>/<kind>/<id>`. Accipiter does not, so nothing can point to a receipt or an alarm.

**Proposal.** Use that form for its own things. Metrics, fields and datasets keep the name that Ceyx already gives them.

**Accepted when**
- Each kind has one owner and one form.
- A name gives no access.

**Without it.** The thread from the source to the decision is cut there.

### REQ-3.13 Break down a change beside the data

**Kind** N, P · **Needed for** 0.9, not urgent · **Touches** API of queries, PRI-5 · **Used by** INV, CAL-2, NTE-2.1 · **After** REQ-2.7; better with REQ-2.10

**Problem.** "Why did it fall?" means asking the same for each zone, product, channel and their crossings, before and after. By the door they are dozens of questions, and between one and another the data can change.

**Proposal.** One question: this metric, these two periods, these dimensions. It gives how much each segment contributed, for each dimension and for the crossings that matter, all of the same instant, and that adds up to the change exactly. The meaning is of Menura, and the calculation is done where the data are. If it is asked as a job, it can be cancelled.

**Accepted when**
- The contributions add up to the total change, to the last cent.
- A metric that cannot be added says how it was broken down, or is refused.
- A segment that the person may not see is not named, and what is hidden is said to exist only if policy allows it.
- It counts as one question, with its estimate beforehand.

**Without it.** Nucifraga does it with many questions, slower and with a smaller reach.

### REQ-3.14 What changed between two publications

**Kind** N, P · **Needed for** 0.9, not urgent · **Touches** SES-4.1, SES-3.7, SES-6 · **Used by** EVD, INV, MEM

**Problem.** "On Monday it said 10 and today it says 9, for the same month." It is the question that takes most trust away. Accipiter can already open a session in the past (SES-4.1) and give both figures, but not say what changed between them.

**Proposal.** Ask for the difference of a question between two publications: which segments changed, and whether because of the data, the definition or both. Say also until when the earlier one can be read, before asking.

**Accepted when**
- The difference says which cause, with its evidence.
- The permissions of today apply to both sides, and if they are not those of then, it says so.
- If that publication is no longer there, it says so.

**Without it.** Nucifraga says that the figure changed, and not why.

### REQ-3.15 What is used and what is not

**Kind** N, P · **Needed for** 0.17 · **Touches** AUD, `contracts/catalog.md` · **Used by** ADV-5.1, NTE-2.1

**Problem.** Nobody knows which metrics and tables are consulted. So nothing is ever withdrawn, and nobody knows whom a change would hurt.

**Proposal.** Totals by metric, field and table: how many times, from how many persons and by which way, by month. Never by person, and under 5 it says "fewer than 5".

**Accepted when**
- No answer allows knowing who asked.
- It is read by authors and administrators.

**Without it.** Nucifraga cannot say "nobody has used this for a year".

### REQ-3.16 What is usual, already calculated

**Kind** N, P · **Needed for** 0.18 · **Touches** publications, cache · **Used by** NTE-2.1, NTE-7.2, CAL-4 · **After** REQ-2.12 to leave out known events

**Problem.** To know if a figure is strange one has to compare it with its history. Calculating it on opening each screen is slow and expensive, and that is why almost nobody warns well.

**Proposal.** When new data arrive, calculate for the metrics that somebody marks or uses most their usual behavior by period and main segments: middle, usual margins, rhythm of the week and the year. It is exact over the data, with its method written, and is given with the figure if asked for.

**Accepted when**
- The same data give the same margins.
- It respects the row rules: a person with a part of the data receives the usual of their part, or nothing.
- With little history it says "not enough".

**Without it.** Nucifraga calculates it by itself, for fewer things.
