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
- **EXP-5.3.** A model writes a language only if it passes that exam, with the pack of that version. The exam runs the results, so it is taken in the CI of Nucifraga with the real modules, and the release brings the signed results by exact version of model. For a model that is not there, such as one of the company, the administrator runs `nucifraga exam` where the programs of the modules are installed.
- **EXP-5.4.** The exam is repeated when the model, the pack or the version of the module changes. An error found in real use becomes a task.
- **EXP-5.5.** To pass: 95 % of the tasks right within 5 rounds and no false result presented as true [Target].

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
