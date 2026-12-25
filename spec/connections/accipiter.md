# Accipiter: the only source of figures

## Purpose

State how questions are asked and how a result becomes evidence.

**Depends on:** `README.md`, `../mind/evidence.md`, `../behavior/identity.md`.

## ACC-1 Rules

- **ACC-1.1.** Every business figure comes from Accipiter, by typed question. No model writes SQL for it, and no person either; the only SQL sent is that of ACC-1.11.
- **ACC-1.2.** The HTTP API is used, not the agents' door, because an investigation needs complete results that the agents' door does not deliver inline. Both have the same permissions.
- **ACC-1.3.** A mission opens one session that fixes model, publication, reference time and zone, so that all its figures belong to the same moment. A deep mission renews it; if the publication changed, it is said.
- **ACC-1.4.** The receipt is verified with the published keys before using the result. Without a valid receipt there is no result.
- **ACC-1.5.** Before a costly question it is checked and estimated, when Accipiter offers it.
- **ACC-1.6.** The person's quota is respected (LIM-2.3): questions are grouped, and one that is equal within the session is not repeated.
- **ACC-1.7.** "It does not exist" and "you may not see it" are the same answer and are told the same.
- **ACC-1.8.** Until the catalog door exists, Nucifraga offers no free question: there is no honest way to know what the person may ask.
- **ACC-1.9.** Accipiter has no screens. Its figures are seen in Ceyx, and its operation will be too (REQ-4.13). By conversation it can be operated here (THG-4.2), with the token and the scopes of the administrator who asks.
- **ACC-1.10.** In the wide-table form, the label and description of each column come signed in the receipt (RCP-2.6a), and Nucifraga uses those and not its own.
- **ACC-1.11.** **Subtotals are asked in standard SQL.** A typed question with several levels is sent in the SQL form of Menura (`GROUP BY GROUPING SETS`, with `GROUPING()` to tell a subtotal from an empty group), and no other question is. The kernel writes that text from the typed question, with no model: every name comes from the `describe` of that person and is quoted, every value is written as a literal of its type, and what cannot be written so is asked one level at a time. Each column is a field or a metric alone, never an expression, and its label and description are those of the same `describe`, because the receipt leaves them empty in this form.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A new publication arrives in the middle of an investigation | All figures of one publication, or the change is stated | ACC-1.3 |
| 2 | A result with an altered receipt | Discarded | ACC-1.4 |
| 3 | A question by zone and product with the totals of each zone and of all | One question in SQL, with the same rows as one question for each level | ACC-1.11 |
| 4 | A filter whose value has quotes and a piece of SQL | It is compared as text, and nothing of it is run | ACC-1.11 |
