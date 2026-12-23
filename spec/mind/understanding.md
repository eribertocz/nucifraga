# Understanding

## Purpose

State how words become a precise question, and when it is right to ask the person.

**Depends on:** `models.md`, `memory.md`, `../kernel/plan.md`, `../connections/accipiter.md`.

## UND-1 From words to a reading

- **UND-1.1.** A **reading** is a typed question: metrics, dimensions, filters, period, comparison and grain, each an element the person may see in Accipiter's catalog. A word that matches nothing is an unknown, never replaced by the nearest one in silence.
- **UND-1.2.** The mind proposes up to 3 readings. The kernel validates each with Accipiter and discards those that do not compile.
- **UND-1.3.** Order of authority for a word: what the person fixed in this conversation; their own confirmed words; the company's vocabulary; the catalog; the model's guess.
- **UND-1.4.** Dates are computed by the kernel from the session's reference time, zone and calendar. A model never computes a date.
- **UND-1.5.** **A question can also arrive already precise.** Whoever sends a `nucifraga.reading` instead of words (a screen, a program, the common test of the platform) is answered without any AI: the kernel validates it, asks Accipiter and writes the fixed sentences. So Nucifraga gives figures with no model configured, and its answers can be compared with those of the other channels.

## UND-2 Asking only when it matters

- **UND-2.1.** When more than one reading remains, and answering all takes at most 3 questions and a fifth of the budget [Default], all are answered. If they lead to the same answer at the precision shown, nothing is asked and the answer says so.
- **UND-2.2.** If they differ, the person sees the readings side by side with their results and chooses. A question without its consequences is asked only when answering all is too costly.
- **UND-2.3.** At most one question per turn, with options, and the most probable one marked.
- **UND-2.4.** The chosen reading becomes a confirmed word of that person, and may be proposed to the company's vocabulary (MEM-2).

## UND-3 Showing it

- **UND-3.1.** Every answer carries its reading in one sentence written by the kernel from the typed question: "Net sales, north region, March 2026 against March 2025." One touch corrects any part, without writing again.
- **UND-3.2.** The false premise is said first: if the person asks why sales fell and they rose, the answer begins there.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | "Sales" may be gross or net, and both give the same direction but another figure | The two are shown to choose | UND-2.2 |
| 2 | Two readings with equal results | No question | UND-2.1 |
| 3 | "Why did it fall?" when it rose | It says that it rose | UND-3.2 |
| 4 | A metric the person may not see | The same as one that does not exist | IDN-4.5 |
