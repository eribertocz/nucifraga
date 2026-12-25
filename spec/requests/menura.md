# Requests to Menura

What is said of Menura was checked against its specification of 2026-12-23. How to read it: `../requests.md`.

### REQ-2.2 Tell exactly how two metrics differ

**Kind** N, P · **Needed for** 0.18 · **Touches** DEP-3.10 · **Used by** NTE-2.2, BLD-2.3, ADV-5.1

**Problem.** Two metrics with the same calculation and different names have different `definition_hash`, because it includes the name. It is a common cause of two names for one figure.

**Proposal.** A second hash for each metric in `menura.model_dependencies`: that of its normalized definition without name, label, synonyms or description. And for any two metrics, **the exact difference**: "the same, but this one leaves out returns". So "almost the same" stops being an opinion.

**Accepted when**
- Two metrics that differ only in name or texts give the same value.
- Another filter or another way of adding gives another.
- `definition_hash` does not change.
- The difference names each filter, field or way of adding that is not the same, and nothing else.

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

### REQ-2.4 Parameters, to answer "what if"

**Kind** N, P · **Needed for** after Nucifraga 1.0 · **Touches** roadmap 1.7.0, 7.3 and 7.4 · **Used by** RDM-1.6

**Problem.** They left 1.7.0 and that row sends to 7.4, where nothing names them. Ceyx (RDM-5.27) and Accipiter still wait for them with an earlier version.

**Proposal.** Give them a number in 7.4 and a version: first, values with name, type and default that travel apart from the text of the query; then, that a metric can read one ("margin with a cost 5 % higher"); and then, scenarios with a name, which change several at once and which any dashboard or answer can use.

**Accepted when**
- The roadmap of the three modules says the same.
- A result with a scenario always says which, and is never confused with the real one.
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

### REQ-2.7 Subtotals in one question

**Kind** N, P · **Needed for** 0.9, not urgent · **Touches** SQG-1, SQG-2; RDM-5.4 of Ceyx · **Used by** CAL-2, INV

**Problem.** With one question for each level, a table with totals costs several questions of the quota of the person, and takes longer.

**Proposal.** One question for all the levels. Answered: Menura 1.8 gives them in standard SQL, as Apache Ossie defines it: `ROLLUP`, `CUBE`, `GROUPING SETS` and `GROUPING()`. It is enough for Nucifraga (ACC-1.11), which no longer asks for an extension of the wide-table form. What Ceyx needs for its RDM-5.4 is said by Ceyx.

**Accepted when**
- For the same sets, the same rows as one question for each level.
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

### REQ-2.10 The tree of a metric: what moves it

**Kind** N, P · **Needed for** 0.9, not urgent · **Touches** `extensions/`, BIZ-1 · **Used by** INV, CAL-2, ADV-2

**Problem.** Sales are customers by frequency by average ticket. Everybody in the company knows it and the model does not say it, so to explain a fall one tries dimensions blindly.

**Proposal.** Declare of which metrics another is made and how (it adds, it multiplies, it divides), and which others influence it without an exact formula, said apart. The exact part is checked: with the same data, the tree gives the figure.

**Accepted when**
- A tree that does not give the figure is refused, with the example that breaks it.
- An influence is never presented as a formula.
- `describe` gives it, with the permissions of each metric.

**Without it.** Nucifraga looks for the cause only by dimensions, and proposes trees that nobody can declare.

### REQ-2.11 Goals

**Kind** N, P · **Needed for** 0.17 · **Touches** `extensions/`, BIZ-1 · **Used by** ADV-1, ADV-3 · **After** REQ-2.3

**Problem.** A goal lives today in a card of a dashboard. Two dashboards can have different goals for the same metric, and nobody can ask "are we going to reach it?".

**Proposal.** Goals as part of the model: metric, period, segment, value, owner and since when. They can also come from a table. A change keeps the earlier one.

**Accepted when**
- The same goal is seen in every dashboard and in every answer.
- Asking for past months gives the goal of then.
- A goal for a segment is seen only by whoever may see that segment.

**Without it.** Nucifraga compares with the past, not with what the company wants.

### REQ-2.12 What happened in the business

**Kind** N, P · **Needed for** 0.9, not urgent · **Touches** `extensions/`, WIN-4 · **Used by** INV, CAL-5, NTE-2.1

**Problem.** Holidays, promotions, closed shops, price changes. They explain half of the rises and falls, and are in no place that a figure can consult.

**Proposal.** A calendar of events in the model: name, dates, to which segments it applies and who wrote it, by hand or from a table. A query can ask which events touch a period, and compare without them.

**Accepted when**
- "Compare with last year without the days of promotion" gives an exact figure.
- An event of one zone does not touch the others.
- It is seen by whoever may see its segment.

**Without it.** Nucifraga warns of falls that everybody expected.

### REQ-2.13 Questions with their approved answer

**Kind** N, P · **Needed for** 0.8 · **Touches** `extensions/`, `menura` as a command · **Used by** UND, MOD, EXP-2

**Problem.** What a company means by "active customers" is learned by examples. Today nobody can write in the model "this question is answered with this query".

**Proposal.** Pairs of question and query, with who approved them and until when they are good, beside the model and tested with it: if a change of the model breaks one or changes its meaning, the check says so. They serve any assistant, and as an exam to choose an AI model.

**Accepted when**
- A change that breaks a pair is refused or named, with the pair.
- A pair names only what whoever asks may see.
- Without pairs, everything is as today.

**Without it.** Nucifraga keeps its own, and other assistants do not take advantage of them.

### REQ-2.14 Tests of a metric

**Kind** N, P · **Needed for** 0.12 · **Touches** `menura` as a command · **Used by** EXP-4, BLD-2

**Problem.** A change in a definition can be valid and give another figure. It is discovered on the dashboard.

**Proposal.** Beside each metric, small cases: these rows, this question, this result. They are run with the validation, without touching real data.

**Accepted when**
- A changed filter makes the case fail and says what was expected.
- They run on any computer, also in the CI.

**Without it.** Nucifraga tests by its side, and its tests do not stay in the project.
