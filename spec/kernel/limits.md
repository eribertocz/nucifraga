# Limits and budgets

## Purpose

State the bounds of every mission, so that cost and time are known before and never surprise.

**Depends on:** `plan.md`, `../mind/models.md`.

## LIM-1 Budgets

- **LIM-1.1.** Every mission has a budget of time, model tokens, module calls and money, fixed with its envelope:

| Kind | Time | Model tokens | Module calls |
|---|---|---|---|
| `answer` | 60 s | 60,000 | 15 |
| `project`, `guide` | 2 min | 100,000 | 20 |
| `diagnose` | 5 min | 200,000 | 40 |
| `investigate` | 10 min | 600,000 | 80 |
| `build` | 15 min | 600,000 | 100 |
| `operate` | 10 min | 200,000 | 60 |
| `round`, for signals; with advice | 2 min | 0; 60,000 | 40 |
| `watch` check | 60 s | 0 | 10 |
| `watch` that found something | 2 min | 60,000 | 20 |
| `routine` | 5 min | 0, except `read` and `judge`: 30,000 | 30 |

  All values are [Default], and waiting for a person does not count as time.
- **LIM-1.2.** The kernel reserves the cost of a step before it and settles after it. A step that does not fit does not start.
- **LIM-1.3.** Near the end of its budget (80 %), the mission is told to conclude. It answers with what it proved and lists what it did not reach. It never ends in silence.
- **LIM-1.4.** The person may add budget once per mission, at most as much as it had, within their own allowance.

## LIM-2 Allowances

- **LIM-2.1.** The limit of the installation per day is in the configuration, and configuring a model asks for it: there is no model without a limit. Within it, the administrator sets allowances for each person and role, in tokens and, where a price is configured, in money.
- **LIM-2.2.** At 80 % the administrator is told; at 100 % what needs a model answers `NUC_LIM_ALLOWANCE` with when it renews. What uses none (precise and confirmed questions, checks of watches, signals, evidence, approvals and stops) goes on. A mission that was running concludes as LIM-1.3 says.
- **LIM-2.3.** Nucifraga respects the limits each module applies to the person, and keeps at least half of them free for the person's own work [Default]. Rounds, watches and signals together use at most a tenth.
- **LIM-2.4.** Without another decision, one person can spend at most a fifth of the allowance of the installation in a day [Default].
- **LIM-2.5.** **By month too.** With a price configured, the administrator sees what was spent in the month and what it will be at this pace, and may set a maximum for the month. It is reached as that of the day.
- **LIM-2.6.** **With several replicas,** each one writes its consumption in its own stream. Before spending, it reserves a slice of the limit of the installation in `allowance/<day>`: what its next steps need, one hundredth of the limit of the day at least. The allowance of a person is reserved in the same way in `allowance/<day>-<p>`. Only a replica that ends in order gives back what it did not use, after its last call and before closing its feed. What was reserved by one that was taken over counts as used that day, because it may only be slow. The maximum of the month (LIM-2.5) is reserved in the same way in `allowance/<yyyymm>`. So the limit is never exceeded, and near its end up to one slice for each replica may stay unused, besides those of replicas that did not end in order. With a directory there is only one replica, and its lock proves that the one before is dead: at the start, what that one had reserved and did not write as used is given back, but one call for each step that was under way.

## LIM-3 Requests

- **LIM-3.1.** At most 3 missions running per person and 50 in the installation for each replica [Default]; others queue, fairly between persons, and state their place. A mission that waits for a person does not count.
- **LIM-3.2.** Fixed bounds: a message of a person, 16 KiB; a request body, 1 MiB; a result used in a plan, 10,000 rows; a text for `read`, 200 KiB; a model answer, 64 KiB of plan or claims.
- **LIM-3.3.** Every input has a bound and is refused before being read further. No structure grows with what an outside party sends.
- **LIM-3.4.** At most 20 missions wait for each person and 500 for each replica, `NUC_LIM_QUEUE_FULL`; and 120 requests a minute for each session or program, without counting following an answer, `NUC_API_TOO_MANY` [Default].

## Codes

`NUC_LIM_ALLOWANCE`, `NUC_LIM_TOO_LARGE`, `NUC_LIM_QUEUE_FULL`, `NUC_LIM_PROPOSALS`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An investigation reaches 80 % | It concludes, stating what is missing | LIM-1.3 |
| 2 | The allowance ends while a change executes | The change completes | LIM-2.2 |
| 3 | One person queues 50 missions | Another person's starts in its turn | LIM-3.1 |
