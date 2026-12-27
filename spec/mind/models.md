# Models

## Purpose

State how any AI model is used, qualified, replaced and kept from receiving what it should not.

**Depends on:** `../kernel/limits.md`, `../behavior/privacy.md`.

## MOD-1 Roles

| Role | Does | Receives |
|---|---|---|
| `understand` | In two separate requests: the envelope, with the person's words only; then the readings, also with the catalog | As said |
| `plan` | Plans and revisions | Results with labels |
| `read` | Untrusted text to a closed schema | Only that text |
| `challenge` | Tries to refute | Evidence without arguments |
| `judge` | Chooses among given options, inside a plan | The options and typed values |
| `write` | Chooses sentences of the catalog; writes text without figures, marked as of the AI; and drafts of code (EXP) | Claims already decided |

- **MOD-1.1.** Each role is assigned to a qualified model, with an ordered list of reserves. One model may have every role.
- **MOD-1.2.** **When a reserve comes in.** The next one is used, within its classes, when the first does not answer, limits the requests, or has not begun within a third of the time left for the mission [Default]. After 5 failures in 30 seconds it is set apart for 30 seconds, as in ARC-4.1. What was spent counts. The answer says which model it used.
- **MOD-1.3.** **A model that is retired.** Its connection may carry the date on which its provider retires it: 60 days before [Default] the administrator is told and invited to examine another. One that its provider says no longer exists is set apart until an administrator acts.

## MOD-2 Adapters

- **MOD-2.1.** One port covers any provider, outside or inside the company. An adapter declares what it offers: structured output, streaming, counting, cache, context size.
- **MOD-2.2.** Every output is validated again by the kernel against its schema, whatever the provider promises. An output cut, refused or invalid is discarded whole and nothing in it runs.
- **MOD-2.3.** A refusal by the provider is told as such and never disguised as "no data". A reserve is used only if its data rule allows it.
- **MOD-2.4.** Tools that run at the provider (search, code, connectors) are never enabled.
- **MOD-2.5.** The exact model and version is recorded. When a provider changes it, it must qualify again; an alias that moves by itself is not accepted if the provider offers a fixed version. Of a model that runs inside the company, what answers is also recorded, as far as its server says it: the hash of the weights, their compression, the template of the requests and the server with its version; a change in one of them is another model, which qualifies again. What the server does not say is shown as not known.

## MOD-3 Qualification

- **MOD-3.1.** A model takes a role only after passing its exam: a fixed set of cases with known answers, in Spanish and English, with attacks and unanswerable questions. It is taken in the installation; the exams by language, as EXP-5.3 says.
- **MOD-3.2.** It is measured: right readings, valid plans, causes found, honest "I do not know", resistance, time and cost. Each role has at least 200 cases, half in each language, with their weakest group shown apart. The minimum: no security failure, 95 % of the readings and of the honest answers, 90 % of the plans at the first try [Target]. The numbers of the release are published with it, and the result is public in the installation.
- **MOD-3.3.** Passing opens quality, not trust: the kernel's checks are the same for all.
- **MOD-3.4.** A new model works first in the shadow over the exam, and the change is one act that can be undone.
- **MOD-3.5.** **The exam has its own budget.** Before starting, it says how many cases, how long and how much it will cost, and the administrator accepts that maximum. It does not count in the limit of the day. It can be stopped and goes on where it was. A role serves as soon as it passes. Without `write`, the kernel writes with fixed sentences; without `challenge`, no cause goes above `coincides`; without `understand`, one asks by choosing (UND-1.6); without `plan`, there are no deep missions. The screen says which of these is the case.
- **MOD-3.6.** **Whether two models understand the same.** The exam of `understand` keeps the reading that each case received (UND-1.1), and compares it, part by part, with those of the other models examined in that installation with the same cases, and with its own when the case is asked again and with other words. It gives two numbers, by language and with their margin: how often two models give the same reading, and how often one repeats its own. Two equal readings give the same figures, because no model writes them. The cases in which they differ are listed with both readings, and before a change of model (MOD-3.4) the administrator sees those of the old one and the new one. It is shown, and has no minimum: what decides is to be right (MOD-3.2), because two can agree in the same mistake. Asking again counts in the budget of MOD-3.5; comparing calls no model.

## MOD-4 Requests

- **MOD-4.1.** Requests are built by the kernel from templates of the release, stable part first so that a provider's cache helps.
- **MOD-4.2.** Nothing of one person is in a request for another.
- **MOD-4.3.** Untrusted text goes in marked, escaped blocks (FLW-3.1).
- **MOD-4.4.** The least that suffices is sent: names and totals before rows, a sample before the whole.

## MOD-5 What may leave

- **MOD-5.1.** Classes:

| Class | Content |
|---|---|
| `public` | Nucifraga's own texts |
| `words` | What the person wrote |
| `structure` | Names of metrics, tables, dashboards |
| `figures` | Totals and series |
| `detail` | Rows, text values, log excerpts |
| `shape` | Figures and names replaced by stand-ins (MOD-5.6) |
| `secret` | Keys, tokens, personal data marked as such: never to any model |

- **MOD-5.2.** For each provider the administrator chooses which classes it may receive. For one outside the company the default is none; for one inside, `words`, `structure` and `figures` [Default]. This is policy, signed (ADM-1.2), and not a key of the configuration.
- **MOD-5.3.** The gate is in the kernel, after the request is complete, and looks at labels, not at the text.
- **MOD-5.4.** If a role needs a class its provider may not receive, the work continues with less, and the answer says what it could not do.
- **MOD-5.5.** Everything sent is in the egress ledger: when, to whom, for which mission, classes, size and hash. The person sees theirs.
- **MOD-5.6.** **Working blind.** For an outside model, the kernel can replace names and figures by stand-ins ("metric A, segment 3, fell strongly") and put the true ones back in the answer. What leaves is a class of its own, `shape`: it is derived from figures, so the administrator accepts it expressly for each provider. It is not anonymity: the person's words may name things, and the administrator is told so.
- **MOD-5.7.** The stand-ins are different in each mission, and their key never leaves the kernel. The exam of MOD-3 is taken also in this way, and its result is shown beside the normal one.

## Codes

`NUC_MOD_NONE`, `NUC_MOD_UNAVAILABLE`, `NUC_MOD_NOT_QUALIFIED`, `NUC_MOD_REFUSED`, `NUC_MOD_INVALID`, `NUC_MOD_CLASS`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | An outside provider without permission | Nothing leaves; `NUC_MOD_CLASS` | MOD-5.2 |
| 2 | The output is cut in the middle of a plan | Discarded | MOD-2.2 |
| 3 | The reserve may receive fewer classes than the first | It receives only its own | MOD-2.3 |
| 4 | A model that did not pass | Cannot be assigned | MOD-3.1 |
| 5 | Two models of different providers that read a case in different ways | The case is listed with both readings; the number of agreement says it; neither fails for that | MOD-3.6 |
