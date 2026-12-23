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

### REQ-3.11 Three facts more in the catalog

**Kind** N, P · **Needed for** 0.6 the first two, 0.17 the third · **Touches** `contracts/catalog.md`, AUD-4.5 to AUD-4.9, DIS-1.5 · **Used by** PRV-3.1, CAL-1.4, ADV-1.2

**Problem.** The catalog lists its keys one by one, so what Menura adds does not arrive by itself. And Accipiter already calculates for its record which fields are personal, but does not tell whoever asks. DIS-1.5 says that it only passes on what the model declares: the personal mark would be an exception, because it is calculated.

**Proposal.** Give for each field whether it is personal, as it calculates it for its record; and for each metric whether it adds (REQ-2.9) and whether higher is better (REQ-2.3).

**Accepted when**
- A field calculated from a personal column is marked; if it cannot be known, it is marked too.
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
