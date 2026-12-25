# Accipiter: the only source of figures

## Purpose

State how questions are asked and how a result becomes evidence.

**Depends on:** `README.md`, `../mind/evidence.md`, `../behavior/identity.md`.

## ACC-1 Rules

- **ACC-1.1.** Every business figure comes from Accipiter, by typed question, never SQL.
- **ACC-1.2.** The HTTP API is used, not the agents' door, because an investigation needs complete results that the agents' door does not deliver inline. Both have the same permissions.
- **ACC-1.3.** A mission opens one session that fixes model, publication, reference time and zone, so that all its figures belong to the same moment. A deep mission renews it; if the publication changed, it is said.
- **ACC-1.4.** The receipt is verified with the published keys before using the result. Without a valid receipt there is no result.
- **ACC-1.5.** Before a costly question it is checked and estimated, when Accipiter offers it.
- **ACC-1.6.** The person's quota is respected (LIM-2.3): questions are grouped, and one that is equal within the session is not repeated.
- **ACC-1.7.** "It does not exist" and "you may not see it" are the same answer and are told the same.
- **ACC-1.8.** Until the catalog door exists, Nucifraga offers no free question: there is no honest way to know what the person may ask.
- **ACC-1.9.** Accipiter has no screens. Its figures are seen in Ceyx, and its operation will be too (REQ-4.13). By conversation it can be operated here (THG-4.2), with the token and the scopes of the administrator who asks.
- **ACC-1.10.** In the wide-table form, the label and description of each column come signed in the receipt (RCP-2.6a), and Nucifraga uses those and not its own.
- **ACC-1.11.** **Several levels are one question.** Subtotals are asked in the wide-table form, with the `grouping_sets` of Menura, and its grouping output tells a subtotal from an empty group. The SQL form is not used for them: there Nucifraga would have to write the joins, and a metric over several datasets cannot be asked. When Apache Ossie defines grouping sets in its Layer 3 and Menura follows, Nucifraga uses that and leaves the extension. Without either, each level is one question.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A new publication arrives in the middle of an investigation | All figures of one publication, or the change is stated | ACC-1.3 |
| 2 | A result with an altered receipt | Discarded | ACC-1.4 |
| 3 | A question by zone and product with the totals of each zone and of all | One question, with the same rows as one for each level | ACC-1.11 |
| 4 | A zone with no name, in that same question | Its row is not taken for a subtotal | ACC-1.11 |
