# Evidence and answers

## Purpose

State what an answer is made of and how the kernel prevents a false figure from reaching a person.

**Depends on:** `calculation.md`, `investigation.md`, `../kernel/flow.md`.

## EVD-1 Evidence

- **EVD-1.1.** Evidence is a receipt of Accipiter whose signature Nucifraga verified, a document of a module with its identity and instant, or a calculation over them. A model is never evidence.
- **EVD-1.2.** A result without a valid receipt is discarded.

## EVD-2 Claims

- **EVD-2.1.** An answer (`nucifraga.answer`) is a list of claims, each of one kind:

| Kind | What it is | Requires |
|---|---|---|
| `fact` | What a module states | Its evidence |
| `calculation` | What CAL computed | Its calculation, marked as computed by Nucifraga and not covered by the receipt |
| `hypothesis` | A possible cause or future | Grade, evidence for and against, what would change it |
| `recommendation` | What could be done | The claims it rests on, and the seven parts of ADV-2.1 |
| `unknown` | What is not known | What is missing and who has it |

- **EVD-2.2.** The person tells the kinds apart by words and shape, not only by color.

## EVD-3 The verifier

- **EVD-3.1.** The writer never writes a figure, a date, a name of the data or a direction. It chooses a sentence of the catalog (EVD-3.9), and the kernel fills its places from evidence: value, unit, rounding, name, "rose" or "fell".
- **EVD-3.2.** The kernel refuses text with digits, number words or words of direction ("rose", "fell", "collapsed", "better") outside a place, in Spanish and English. Before looking, the text is normalized (NFKC), and any character that Unicode counts as a number, of any alphabet, is refused. This filter helps with what is left free (EVD-3.8); in an answer what guarantees is EVD-3.9. It is not applied to code, but it is to the comments that the AI adds or changes, compared with the file received; those of a person are kept as they are (EXP-3.1). An explanation names what is in the code, never in a comment, only as a place, shown with the form of code and its line.
- **EVD-3.3.** Superlatives and comparisons ("the highest", "more than") are places too, computed over the complete set.
- **EVD-3.4.** Claims of one answer cannot contradict each other over the same quantity; two different figures for one thing are shown as a disagreement with both receipts.
- **EVD-3.5.** Causal words are allowed only from the grade that permits them (INV-2.4). "Probably" and the like come from a closed table.
- **EVD-3.6.** If a text fails twice, the kernel writes the answer with fixed sentences. There is always an answer, less elegant and equally true.
- **EVD-3.7.** Freshness, filters, partial data and the reading always accompany the figure. They cannot be omitted by the writer.
- **EVD-3.8.** **Where the AI writes freely:** a question to the person; the reason of a proposal; and what the person asks for expressly: an idea, code with its explanation and that of its corrections (EXP-5, EXP-6), the explanation of a craft (CRF-1.1), or a text to use outside (ADV-2.5). Nowhere else. It goes apart from every answer, with the mark "Written by AI, not verified"; code has it beside it and not inside the file (LAW-2.2), and is proved by EXP-6. If a text to use outside needs a figure, it goes in a whole sentence of the kernel (EVD-3.9), with its metric, period and segment, never alone. Its words may still be false ("it sold half"): what is promised is that nobody can take them for a verified figure, and not that the filter stops them all.
- **EVD-3.9.** **An answer has only sentences of the kernel.** Every sentence of an answer, a notice, a signal, an advice or the progress comes from a closed set of the release (EVD-6), in which the metric, the period and the segment are places. The AI chooses which and in what order, and writes none. `nucifraga.answer` has no field of free text.

## EVD-4 Checking again

- **EVD-4.1.** Each figure opens its evidence with one touch: question, receipt, calculation, and "ask again now".
- **EVD-4.2.** An answer can be checked outside Nucifraga: the receipts by Accipiter's public keys, the calculations by `recalculate`.
- **EVD-4.3.** When data or a definition changes later, a saved answer says that it is no longer the same and what changed.
- **EVD-4.4.** **"This is wrong".** Every answer has it, with four choices: you did not understand me; the figure is not right; the explanation is not right; something is missing. The first one opens the correction. For the others, the person sees and chooses what to send: the metric, the reading and the receipt go to the owner of the definition or, without one, to the authors; never the conversation. Whoever receives it answers "corrected", "it is right, because..." or "it is of another". The person is told. What repeats about the same metric is one case.

## EVD-5 Its own score

- **EVD-5.1.** Hypotheses and projections whose outcome becomes known are scored by grade and kind. The score is public in the installation.
- **EVD-5.2.** With fewer than 30 outcomes it says "not measured yet". If "probably" holds less than it promises, the kernel lowers the word for that kind until it improves.

## EVD-6 The catalog of sentences

- **EVD-6.1.** Each sentence of EVD-3.9 has an identifier, the claims it can state, its places with their type, and its text in Spanish and English in ICU MessageFormat, with plurals. It is reviewed as code: no sentence enters without an example in each language and with values 0, 1 and many, empty and negative.
- **EVD-6.2.** **Names given by the company have no gender or number that the kernel knows.** They go beside a word of ours, which does: "la métrica «Ventas netas» bajó", never "las ventas netas bajaron". An author may write, in the vocabulary, how a name is said; without it, the neutral form is used.
- **EVD-6.3.** A place without value uses the sentence for the unknown; it is never left blank.
- **EVD-6.4.** The first catalog, for the first answer:

| Family | Says |
|---|---|
| Value | A figure, its period, filters and date |
| Comparison | Two figures, difference, percentage and direction; or that they are equal |
| Reading | What was understood |
| False premise | It did not fall: it rose |
| Order | The first ones, and how many were compared |
| Share | A part of the total |
| Usual | Inside or outside its usual variation |
| Split | Where the change is |
| Cause | One for each grade of INV-2.4 |
| Discarded | What was looked at and is not |
| Freshness | Up to when, incomplete, late |
| Disagreement | Two figures for one thing |
| Unknown | What is missing and who has it |
| Not allowed or missing | One single sentence for both (IDN-4.5) |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The hostile model writes "sales were 5 million" or "tripled" | Refused; fixed sentence | EVD-3.2, EVD-3.6 |
| 2 | It places a correct figure beside the wrong region | Impossible: name and value come from the same row | EVD-3.1 |
| 3 | A receipt with one altered byte | Discarded | EVD-1.2 |
| 4 | "The highest" over a result that was cut | Refused or completed first | EVD-3.3 |
