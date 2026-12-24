# Mission engine

## Purpose

State how a mission lives: its states, how it survives a crash, and how an effect happens at most once.

**Depends on:** `storage.md`, `../kernel/plan.md`, `../kernel/approval.md`.

## RUN-1 A mission

- **RUN-1.1.** A mission belongs to one person, the pair (issuer, subject), and one conversation, watch, mandate or round. It never changes owner.
- **RUN-1.2.** Kinds, a closed list: `answer`, `investigate`, `project`, `build`, `diagnose`, `operate`, `guide`, `watch`, `routine`, `round`.
- **RUN-1.3.** States:

| State | Meaning | Leaves to |
|---|---|---|
| `queued` | It waits for its turn (LIM-3.1) | `understanding`, `planning`, `cancelled` |
| `understanding` | Goal being made precise | `planning`, `waiting_person`, `cancelled`, `failed` |
| `planning` | A revision is being written or checked. It goes to `answering` when nothing more can be planned or its budget ends | `running`, `answering`, `waiting_person`, `cancelled`, `failed` |
| `running` | Nodes execute | `planning`, `waiting_person`, `waiting_module`, `answering`, `cancelled`, `failed` |
| `waiting_person` | A question or an approval is open | `planning`, `running`, `cancelled`, `expired` |
| `waiting_module` | A long job of a module runs, or the module is down | `running`, `answering` at its time limit, `cancelled`, `failed` |
| `answering` | Answer being written and verified | `done`, `failed`, `cancelled` |
| `done`, `failed`, `cancelled`, `expired` | Final | — |

- **RUN-1.4.** Every transition is an event of the mission's stream, written before it takes effect. The state is only ever the result of reading the stream. Transitions in a row that cause nothing outside (no call, nothing shown) are written in one batch.
- **RUN-1.5.** A mission waiting for a person expires after 7 days [Default].
- **RUN-1.6.** **Paused** is not a state but a mark that the brake or an upgrade puts on any of them: nothing new starts until it is removed. The kernel ends as `cancelled`, with `NUC_RUN_QUARANTINED`, a mission of THR-7.2.
- **RUN-1.7.** A final mission does not come back. Correcting or continuing it creates another one, linked to it, that uses again what is still valid.
- **RUN-1.8.** **The identifier of a mission is calculated,** not drawn: from the person, the program and the key of the client; or from the watch, mandate or round and the instant or load that made it due (FMT-2.9). As event 1 can be created only once, two replicas cannot begin the same one twice.

## RUN-2 One owner at a time

- **RUN-2.1.** The owner of a mission is the replica that wrote the last of these events: that it begins, or `taken`, which names it in `by` (STO-1.12). A replica shows that it is alive once for all its missions (STO-1.12). When its mark has not changed for 30 seconds, by the clock of whoever looks, another may take over its missions [Default]. This only avoids useless work: no guarantee rests on it, nor on any clock.
- **RUN-2.2.** Taking over is itself an event of the mission's stream. Because event `n+1` can be created only once (STO-1.2), a replica that was paused and wakes up finds its place taken: its write is refused and it abandons the mission.
- **RUN-2.3.** A replica acts only on a stream it has read to the end.

## RUN-3 An effect at most once

A paused replica can send a call after another has taken over, and a call can reach a module late.
No lease or clock prevents that. The module that receives the change must be able to refuse it.

- **RUN-3.1.** Every capability of level `change` declares its **guard**:

| Guard | Meaning |
|---|---|
| `key` | The module keeps the idempotency key and answers a second call with the first outcome. The registry says for how long |
| `expected_state` | The call names the state it was approved on, and the module refuses it if the state is another |
| `none` | The module offers neither |

- **RUN-3.2.** The order is always: record the intent with its guard; call; record the outcome.
- **RUN-3.3.** After an intent without an outcome, the replica that continues asks the module. "Done" is recorded as done. (What `expected_state` asks of the module is in RUN-3.9.) "Not done" is trusted as final only with guard `key` or `expected_state`; the same call, with the same guard, may then be sent again. With `key`, this holds only while the module still keeps it, counted from the intent with an hour of margin. Later, "not done" means what RUN-3.4 says.
- **RUN-3.4.** With guard `none`, "not done" means only "not yet". The proposal becomes `unknown`, nothing is sent again, and a person is told exactly what to look at. It is never presented as done or as failed.
- **RUN-3.5.** A capability with guard `none` is never covered by a mandate, unless the registry marks it as harmless to repeat, which is decided when the capability is added.
- **RUN-3.6.** The protocol of RUN-2 and RUN-3 has an executable model that explores every order of calls, pauses, crashes and losses within stated bounds. It runs in CI, and a change to these rules starts by changing the model.
- **RUN-3.7.** Calls of level `observe` and `prepare` are retried at most 3 times with growing, jittered waits, only on errors the module marks as transient.
- **RUN-3.8.** A change that replaces something that another person may have edited needs `expected_state`; `key` alone prevents repetition, not overwriting. Without it, the capability counts as guard `none` for its risk (APR-6.4).
- **RUN-3.9.** **A state that can come back is not a guard.** `expected_state` counts only if the identifier of the state is never repeated, such as a number that only grows. Where it is calculated from the content, undoing gives back the same one, and a call that was asleep would be accepted again: there the capability needs `key` too, or counts as `none`. The registry says which it is. `models/effect_protocol.py` includes the person who undoes meanwhile.

## RUN-4 Order, stop and resume

- **RUN-4.1.** Nodes whose inputs are ready run in parallel, at most 4 per mission [Default]. Results are recorded in node order, so the same inputs give the same stream.
- **RUN-4.2.** A person can stop a mission at any instant. No new node starts; running reads are cancelled at the module; a `change` already sent is followed to its outcome.
- **RUN-4.3.** On the stop signal the service accepts no new mission, ends or checkpoints its steps, closes its feed if nothing in it is open (STO-1.12), and exits 0 within 30 seconds.
- **RUN-4.4.** Closing the screen does not stop a mission. A door reads events after a sequence number, so nothing is lost on reconnecting.
- **RUN-4.5.** When permissions change, the next call uses them. Results already read under lost permissions are not used in a new answer (IDN-4.4).

## RUN-5 The black box

- **RUN-5.1.** From a mission's stream alone, `nucifraga replay` repeats every decision of the kernel, with no model, no module and no effect. For that, each decision that depended on a value records what it needs (the result of the comparison, the hash of the input). It answers "why was this allowed, or refused?" for any past mission while its stream is kept. Figures are calculated again only while their evidence is kept (STO-2.1).
- **RUN-5.2.** Before a release, the kernel replays the recorded missions of the test corpus. Any decision that differs is listed and must be accepted by a person.
- **RUN-5.3.** Replay shows values only to whoever could see them (IDN-4); others see the decisions without values.

## RUN-6 The brake

- **RUN-6.1.** The installation has three positions: `normal`; `read_only`, where only what is `observe` starts; and `stopped`, where no mission runs. An administrator tightens it with one act, from the screen or the command; loosening it is done only on the screen, as RUN-6.2 says. What is refused by it answers `NUC_RUN_BRAKE`. Each cause (an administrator, a damage, a restore, a configuration) is kept apart in `authority`, with its position. The one in force is the tightest of those open. Each one is closed only by its own signature, and the screen shows all of them.
- **RUN-6.2.** The brake works with every model down and without Ceyx. Releasing it is signed with the passkey of an administrator, and says what waits. On releasing: mandates that only the brake had paused go on by themselves; an approval whose time passed is `expired`, and the person is told; and an act half done goes on only if whoever signed it says so, on the own address and seeing what was done. If they say no, or the signed time passes, it ends as `failed`, with the outcome of each call.
- **RUN-6.3.** Nucifraga puts itself in `read_only` when its record does not verify, and tells the administrator why. **It has a way out:** an administrator signs a record that names the exact place of the damage and what is lost, and it continues from there. First `authority` is completed from the outside copy, and that signature is judged with it; an event that exists outside is never given as lost. If the outside place is configured and does not answer, this waits, or follows APR-4.18; `audit verify` shows it always, as a restore. When the result of one capability differs from what was promised (APR-4.4) 2 times in 24 hours [Default], only that capability is stopped.
- **RUN-6.4.** **Two things make the brake certain.** Before writing an approval, a start, each call, a mandate or its use, the brake is read from the storage, never from memory. And the brake writes a pause in the stream of each act already approved, begun or in force, so that either the pause or the next step wins, never both, although a replica was asleep. Only then is it shown as "in force", within 10 seconds [Target], with the list of what had already begun. A reading that was running may finish.

## RUN-7 Three speeds

- **RUN-7.1.** **Reflex:** a question this person already confirmed, on the same version of the semantic model, is asked again to Accipiter without any AI. **Quick:** one plan, one round. **Deep:** several rounds, for causes and projections.
- **RUN-7.2.** The mission starts at the lowest speed that fits and rises when it does not suffice, saying so. The person can ask for more or less depth.
- **RUN-7.3.** A reflex never returns a stored figure as current: the understanding is reused, the data is not.

## Codes

`NUC_RUN_BRAKE`, `NUC_RUN_QUARANTINED`, `NUC_RUN_EXPIRED`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Crash injected after every single event of a sample of each mission kind | Every mission reaches the same final state; no `change` with effect twice | RUN-1.4, RUN-3 |
| 2 | A replica pauses, another takes over, the first wakes up | Its write is refused and it abandons | RUN-2.2 |
| 3 | The module executes a change and its answer is lost | Outcome found; one effect | RUN-3.3 |
| 4 | The first call arrives after the second replica asked, with each guard | One effect with `key` and `expected_state`; `unknown` with `none` | RUN-3.3, RUN-3.4 |
| 5 | Stop during a query | Accipiter receives the cancellation; state `cancelled` | RUN-4.2 |
| 6 | Replay the stored streams of a release with the next release | The kernel takes the same decisions, or the difference is listed and accepted | RUN-5.2 |
| 7 | "Read only" with a mission about to change something | The change does not start | RUN-6.1 |
| 8 | A question already confirmed, asked again | Answered without a model, with a new receipt | RUN-7.1 |
| 9 | The brake while a replica that had already checked is asleep; it wakes | It starts nothing | RUN-6.4 |
| 10 | An orderly stop with a mission that waits, an approved act and a watch; it starts again, also two days later | All three go on | RUN-4.3, STO-1.12 |
