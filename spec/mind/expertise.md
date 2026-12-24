# Expertise in each language

## Purpose

State how Nucifraga writes and reads the languages of the modules as a specialist does, and how that is
proved. Parity (CAP) says that it may do something; this file says that it does it well.

**Depends on:** `building.md`, `models.md`, `../connections/README.md`.

## EXP-1 The languages

| Where | Language | What is written in it |
|---|---|---|
| Mergus | SQL of DuckDB | Models `.sql`: steps as top-level common table expressions |
| Mergus | Polars, in Python | Models `.py`: functions that return a recipe, only with what Mergus admits |
| Mergus | TOML | Project, sources, folders, tests, options. Not transformations |
| Menura | YAML in the OSSIE form, with the extensions of Menura | Datasets, relationships, metrics, roles |
| Ceyx | JSON of `ceyx.dashboard` | Dashboards. It is read as JSON; it is changed with the edit operations of Ceyx, never by rewriting the document |
| Accipiter | Its request in JSON | Questions about figures |

- **EXP-1.1.** The list grows with the modules. A language without its pack (EXP-2) and its exam (EXP-5) is `guide`: explained, not written.

## EXP-2 Knowledge of the installed version

- **EXP-2.1.** What the model remembers is not the source. Each language has a **pack**: schema, reference, examples that pass, examples that fail with their error, and what changed between versions. It is built from the published material of the module and of its engine.
- **EXP-2.2.** The pack matches the version the module says it uses. With another version, it says so and works only with what both share.
- **EXP-2.3.** The kernel gives the model only the parts the task needs, and the answer to an error includes the page that explains it.
- **EXP-2.4.** A pack is data with an origin and a hash, reviewed as a dependency. Its text gives no orders.
- **EXP-2.5.** The style and names of the company's own project prevail over those of the pack.
- **EXP-2.6.** The pack of DuckDB includes what Mergus fixes: sessions in UTC, and that adding whole numbers gives `DECIMAL(38,0)` (MG-REQ-0605, MG-REQ-0604.2).

## EXP-3 Writing

- **EXP-3.1.** The smallest change. Comments, order and style that a person wrote are kept: no formatter is run over their file. In TOML of Mergus one value is changed by its place in the text, and the result must read the same except for that value. When a door offers `mergus config` (planned for its 0.13), it is used. `mergus fmt` reorders, so it is only for new files. Models in `.py` have no formatter.
- **EXP-3.2.** **Which engine.** SQL by default. Polars when the step is clearer or possible only there, and it says why. The language of an existing model is not changed unless asked.
- **EXP-3.3.** Every identifier (table, column, metric, panel) exists in what was read. The owner of the language checks it, because a second reader of SQL would be a second truth: Menura as a library, Ceyx in the draft, and Mergus when preparing the plan. `mergus validate` does not look at the data; from its 0.9 it also says which types of column it does not admit. What the owner has not checked is shown with "not checked yet".
- **EXP-3.4.** For each transformation it states, before writing: what one row is, which key it has, what happens with empty values, in which time zone a day is counted, and which totals must be kept.

## EXP-4 That it is true, not only valid

- **EXP-4.1.** That something runs proves nothing about the figure. What EXP-3.4 states becomes tests of Mergus or checks of the figures of Menura, before writing the code.
- **EXP-4.2.** Four checks, always: the key does not repeat; totals that must be kept are kept; rows that enter and leave are counted; and a small example, calculated apart, gives the expected.
- **EXP-4.3.** The small example contains the traps that apply: repeated on the other side of a join, without a match, empty, midnight in another zone, codes with zeros at the left, equal dates, an empty group.
- **EXP-4.4.** The expected result of the example is written from the request, by a separate call that does not see the code. If they differ, a person is asked what is right.
- **EXP-4.5.** The checks run in the module's isolated trial, never inside Nucifraga (BLD-2.2). Until Mergus offers its trial from afar (REQ-1.7), the person runs one command and the proposal says "not tried yet".
- **EXP-4.6.** **When moving between SQL and Polars**, both versions run on the same rows and are compared. Known differences are in the pack: the sum of nothing, the order of empty values, whole division of negatives.
- **EXP-4.7.** Slow is also wrong: the plan of the engine is read, when the trial gives it (REQ-1.7), and a step that reads much more than it needs is told.

## EXP-5 The exam

- **EXP-5.1.** Each language has an exam of real tasks: write, correct, explain, move, make faster, and find the silent error. It is graded by running the result, not by its look.
- **EXP-5.2.** At least a third of the tasks run without error in their wrong form [Default].
- **EXP-5.3.** A model writes a language only if it passes that exam, with the pack of that version. The exam runs the results, so it is taken in the CI of Nucifraga with the real modules, and the release brings the signed results by exact version of model. For a model that is not there, such as one of the company, an administrator begins it with `nucifraga exam` or on the screen of models, and approves it there as one act, because the trial of Mergus asks for its permission `change` (REQ-1.7) although it changes nothing: it goes with their own grant, never with that of the machine. It sends what the model wrote only to the owner of the language, with invented data. SQL, Polars and TOML, which run, only to the isolated trial of Mergus (REQ-1.7): no network, no secrets, no real destination; without it they stay closed for that model. YAML goes to Menura as a library and JSON, from 0.13, to a draft of Ceyx, as EXP-3.3 says: neither runs code. Nucifraga runs none of it itself.
- **EXP-5.4.** The exam is repeated when the model, the pack or the version of the module changes. An error found in real use becomes a task.
- **EXP-5.5.** To pass: 95 % of the tasks right within 5 rounds and no false result presented as true [Target].

## EXP-6 Reading the error and correcting

What the model writes first is a draft. It is worth what the checks say of it.

- **EXP-6.1.** **From the cheapest check to the dearest,** and it stops at the first that fails: (1) it can be read as that language; (2) every name exists and every type fits, by the owner of the language (EXP-3.3); (3) it runs in the isolated trial on a small set; (4) the four checks of EXP-4.2. Which of them could not be done is always said.
- **EXP-6.2.** **What comes back** (`nucifraga.finding`): the check, the code of the module or the kind of error of the engine, the file, the line and column when it gives them, that line, the names that do exist and are near, and the page of the pack that explains it. A failed check of EXP-4.2 says the expected, the obtained and the step where the difference begins.
- **EXP-6.3.** **An error can carry data.** DuckDB and Polars quote the value that they could not convert, which can be the mail of a person [Checked with DuckDB 2.0.1 and Polars 2.2.0, 2026-12-23]. The kernel takes from the error only what EXP-6.2 lists. A quoted value has the label of its column: it goes to the model only if that class may (MOD-5); otherwise, "a value of `fecha` that is not a date" goes. The text is of origin `data` and gives no orders.
- **EXP-6.4.** **Correcting is not hiding.** In a round of correction the tests, the expected example and the totals of EXP-4.1 cannot be changed, nor a row left out, an error turned into empty (`strict=False`, `TRY_CAST`), a join changed to lose what is over, or a step removed, without saying it as a decision that the person sees. The hint of an engine is not followed by itself: Polars suggests `strict=False`, which turns what it does not understand into nothing.
- **EXP-6.5.** **It corrects the cause.** Each round states in one sentence what failed and what it changes, and touches only that. If the same finding comes back twice, it writes that step again from its statement (EXP-3.4) instead of patching. If a round makes it worse, it goes back to the best one. If the signed policy gives the role `write` to several models (MOD-1.1), the one with the best mark in the exam takes the last two rounds, within the classes that it may receive (MOD-5).
- **EXP-6.6.** At most 5 rounds (BLD-1.2), within the budget of the mission. **If it does not succeed it proposes nothing:** it gives the best draft, marked "Does not work yet", with the line that fails, what it tried and what it needs to know.
- **EXP-6.7.** **What the person sees.** While it works, one line: "Checking: 2 of 5. The column `tiend` does not exist; it was `tienda`". At the end, the code, what was checked with its result, and one touch away the rounds. Never "it is correct": "it ran, and these checks passed". The native message of the engine and its traceback, when the module gives them, are also one touch away, as they came, labelled as the text of that engine, with paths relative to the project, and only for whoever may see those rows.
- **EXP-6.8.** **The same serves for the code of a person.** One pastes it, or opens a failed run of Mergus, and it gives the cause, the line and the smallest correction as a proposal. It never changes it by itself.
- **EXP-6.9.** What was corrected often feeds the exam and the pack (EXP-5.4), without data or names of the company. The administrator sees, for each language and model, how many were right at the first round, how many needed correction and how many were not achieved.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A join that repeats sales and runs without error | Stopped by the key and the total | EXP-4.2 |
| 2 | An integer division that keeps key and runs | Stopped by the example | EXP-4.2 |
| 3 | A function that the installed DuckDB no longer has | Not used; the pack has the present one | EXP-2.2 |
| 4 | A TOML with comments, one value changes | One line changes | EXP-3.1 |
| 5 | A column that does not exist | Mergus names it when preparing the plan, and it is corrected before proposing | EXP-3.3 |
| 6 | A Polars model imports a library Mergus does not admit | Refused before proposing | EXP-1 |
| 7 | A title is changed in a dashboard | One edit operation of Ceyx, not a new JSON | EXP-1 |
| 8 | `sum(monto)` gives 150 and, after joining a table that repeats the shop, 300; there is no error | Stopped by the key and the total, naming the join | EXP-6.1, EXP-4.2 |
| 9 | A text that is not a date, with a mail inside, makes the conversion fail | The model receives the column and the kind of error, not the mail | EXP-6.3 |
| 10 | The model repairs it with `strict=False` | Refused as a correction; shown as a decision, with how many rows it empties | EXP-6.4 |
| 11 | A test fails and the model changes the test | Refused | EXP-6.4 |
| 12 | The same error in two rounds | The step is written again | EXP-6.5 |
| 13 | Five rounds without success | A draft marked "Does not work yet"; no proposal | EXP-6.6 |
