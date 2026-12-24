# Mandates and earned autonomy

## Purpose

State how a person lets Nucifraga repeat a routine without asking each time, within bounds that
cannot grow by themselves.

**Depends on:** `approval.md`, `../behavior/identity.md`.

## MND-1 A mandate

- **MND-1.1.** A `nucifraga.mandate` holds: the trigger; the exact capabilities; the targets, by identifier; the limits of each argument; the most executions in total and per day; the conditions that stop it; whom to tell; the start and the end. The mandate keeps the zone with which it was signed (`time_zone`), and its sentence says it.
- **MND-1.2.** It covers only capabilities of level `change` that can be undone, or repeated without harm, and that can be rehearsed or need no rehearsal by their nature, such as loading a day again. Never `reserved`.
- **MND-1.3.** It lasts at most 90 days [Default] and is never renewed by itself.
- **MND-1.4.** A person grants it for what that person may do alone. It has **its own grant**, asked when it is signed, with only the scopes of its capabilities, encrypted, bound to it and destroyed at its end (IDN-3.8). If the person loses the permission, it stops when its last token expires, one hour at most, and pauses; it ends as MND-2.8 says, or at once if the person or an administrator cuts it. The administrator is told.
- **MND-1.5.** It is written in one readable sentence made by the kernel from its fields, not by a model. For example: "If late sales arrive for any of the last 3 days, load those days again, at most once a day, until 30 March." Retrying a temporary failure is not an example: Mergus already does it.
- **MND-1.6.** Granting one asks a fresh sign-in and is signed with the passkey (IDN-2.5, APR-4.10). Resuming a paused one is signed in the same way.

- **MND-1.7.** **Test against the past.** Before granting, the kernel shows what the mandate would have done in the last 30 days with the history the modules keep: how many times, on what, and when it would have stopped. If there is no history, it says so.
- **MND-1.8.** Mandates of one person on the same target and capability that have not ended share their limits: the lowest per day of them; and, for the total, each one counts every use since its own start, whichever mandate made it. Each use is reserved first in the stream `uses/<h>` (FMT-2.9), and then in that of the mandate. A use reserved only in the first counts as used.

## MND-2 Running under a mandate

- **MND-2.1.** The kernel compares each execution with the mandate exactly as with an approval. What does not fit becomes an ordinary proposal.
- **MND-2.2.** A mandate pauses by itself after 2 failures in a row, a result different from the one expected, or a new version of the module that changed the capability.
- **MND-2.3.** Each execution is told to its owner in one line a day in "For you", or at once when it fails.
- **MND-2.4.** The owner and any administrator can stop one mandate, or all, with one act that needs no model and works with every model down.
- **MND-2.5.** A trigger is a typed condition (PLA-5.3) on a watch or an event of a module, never text. The limits of an argument are written with the same conditions.
- **MND-2.6.** Each use is reserved as MND-1.8 says before the call, so two replicas can never exceed the limit together. A reserved use with an unknown outcome counts as used.
- **MND-2.7.** Stopping or pausing is an event of that same stream, so either the stop or the next use wins, never both, as in APR-4.6.
- **MND-2.8.** **States:** `active`; `paused`, by the brake, from which releasing it returns; or by MND-2.2, a refusal (IDN-4.2, MND-1.4), a grant that was lost or ended (IDN-3.7, DEL-4.9), the fall of the signature that resumed it (APR-4.21) or its owner, from which its owner resumes it with a signature, never while the brake is on; if it has no grant, resuming asks for a new one; and `ended`, which has no return: its date or uses, stopped by its owner or an administrator, the signature that granted it fell (APR-4.21), the owner was cut or removed or withdrew the consent in Nucifraga, or 7 days of refusals (IDN-4.2). On ending, its grant is destroyed.

## MND-3 Earned autonomy

- **MND-3.1.** Nucifraga may suggest a mandate when at least 10 proposals of the same capability and scope were approved without change in 60 days, none was undone and all outcomes were verified [Default]. It shows that record.
- **MND-3.2.** The suggestion is made once; if declined, not again for 90 days.
- **MND-3.3.** Only a person widens, renews or grants. No measure, however good, does.
- **MND-3.4.** The administrator may forbid mandates altogether or by capability.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A second reload in a day under "at most once" | An ordinary proposal | MND-2.1 |
| 2 | A mandate for deleting for good or granting a role | Refused when created | MND-1.2 |
| 3 | The owner is deactivated | No execution after its last token expires, one hour at most; the administrator is told | MND-1.4 |
| 4 | "Stop all" with every model down | Works | MND-2.4 |
| 5 | A restore | Every mandate ends and is offered again | STO-4.9 |
| 6 | Two replicas start the last permitted use at once | One executes; the other proposes | MND-2.6 |
