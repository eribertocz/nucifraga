# Requests to Menura

What is said of Menura was checked against its specification of 2026-12-23. How to read it: `../requests.md`.

### REQ-2.2 Tell that two metrics are the same calculation

**Kind** N, P · **Needed for** 0.18 · **Touches** DEP-3.10 · **Used by** NTE-2.2, BLD-2.3, ADV-5.1

**Problem.** Two metrics with the same calculation and different names have different `definition_hash`, because it includes the name. It is a common cause of two names for one figure.

**Proposal.** A second hash for each metric in `menura.model_dependencies`: that of its normalized definition without name, label, synonyms or description. "Almost the same" is not asked, because it has no exact meaning.

**Accepted when**
- Two metrics that differ only in name or texts give the same value.
- Another filter or another way of adding gives another.
- `definition_hash` does not change.

**Without it.** Nucifraga compares results, slower and less certain.

### REQ-2.3 Say if higher is better

**Kind** N, P · **Needed for** 0.17 · **Touches** BIZ-1, BIZ-2 · **Used by** ADV-1.2, ADV-3.2, EVD-3.2

**Problem.** "It improved" cannot be said without knowing which way is good. Neither Menura nor Apache Ossie has a mark for it.

**Proposal.** An optional key of the extension `business`, only for metrics: `better`, with `higher` or `lower`. If it is missing, it is not known, and nobody guesses. `describe` gives it.

**Accepted when**
- It changes no plan, SQL or cache key.
- Another value, or the key outside a metric, refuses the model.
- It appears in `describe`.

**Without it.** The answer says "rose" or "fell", never "improved".

### REQ-2.4 A place on the roadmap for the parameters of a query

**Kind** N, P · **Needed for** after Nucifraga 1.0 · **Touches** roadmap 1.7.0, 7.3 and 7.4 · **Used by** RDM-1.6

**Problem.** They left 1.7.0 and that row sends to 7.4, where nothing names them. Ceyx (RDM-5.27) and Accipiter still wait for them with an earlier version.

**Proposal.** Give them a number in 7.4 and a version: first, values with name, type and default that travel apart from the text of the query; afterwards, that a metric can read one. Nucifraga is in no hurry.

**Accepted when**
- The roadmap of the three modules says the same.
- A value never enters the text of the SQL and does enter the cache key.

**Without it.** Simpler simulations, over results already obtained.

### REQ-2.6 An explanation of a figure for the person who asked

**Kind** N, P · **Needed for** 0.8, not urgent · **Touches** F40 of 1.10.0, SCY-4a.1, ARC-6.2, PLN-7 · **Used by** EVD-3.9; DIS-8.1 of Accipiter

**Problem.** The present explanation is confidential, because it names policies and hidden data, and is only in English.

**Proposal.** A second form, not in prose: a closed list of entries (code, references and values) with metrics, filters, period, grain and path, only of what `describe` gives to that same person. Without SQL, policies or roles. Whoever shows it writes the sentence in its language.

**Accepted when**
- Every name in it is in the `describe` of that person.
- Nobody can learn from it that a policy exists.
- The list of codes is published with an example of each.

**Without it.** Nucifraga writes it with what the receipt allows.

### REQ-2.7 Subtotals also without writing SQL

**Kind** N, P · **Needed for** 0.9, not urgent · **Touches** SQG-1, SQG-2; RDM-5.4 of Ceyx · **Used by** CAL-2, INV

**Problem.** 1.8 gives subtotals only in the form of SQL. Ceyx and Nucifraga ask in the wide-table form, and cannot use them.

**Proposal.** In that form, a list of sets of dimensions, with a mark in each row that tells a subtotal from an empty group. Same limits and meaning as in SQL. It answers also RDM-5.4 of Ceyx.

**Accepted when**
- For the same sets, the same rows as the form of SQL.
- The subtotal of an average is not an average of averages.
- 65 sets give a typed error.

**Without it.** One question for each level.

### REQ-2.9 Say if a metric can be added

**Kind** N, P · **Needed for** 0.6 · **Touches** DSC-2, `extensions/additivity.md`; RDM-5.3 of Ceyx · **Used by** CAL-1.4

**Problem.** Adding averages or balances of several days gives a false figure. Menura knows which can be added, but `describe` does not say it. Ceyx asks for the same.

**Proposal.** In `describe`, for each metric: it adds, it adds except over one field (which), or it does not add. For derived ones, "does not add".

**Accepted when**
- An average or a distinct count never says that it adds.
- A balance says over which date it does not.
- It is seen by whoever sees the metric.

**Without it.** Nucifraga adds nothing by itself: it asks again for each total.
