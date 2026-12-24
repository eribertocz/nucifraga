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
- **UND-1.6.** **Asking by choosing.** "Ask" always has a form without AI: what to measure, by what, for which period, compared with what, and only for which values. Each list is searched by typing and holds only what that person may see and what can be combined. The sentence of UND-3.1 is seen while it is made. Without a model it is the first thing shown, with "Here no AI answers", and what the person had typed is used to search the lists. With one, it is what "correct" opens.
- **UND-1.7.** **A value that was typed is looked for before it is used,** so that "NORTE" or "nórte" find "Norte". (1) Accipiter is asked with its search by value, which covers the fields that its administrator declared, ignores case and accents and never searches a personal one. (2) When the catalog says which fields are personal (REQ-3.11), for the fields of text that are not personal, those of (1) where nothing was found included, it asks for their values, with what the person may see, 1,000 at most, and the kernel compares them without case, accents or one letter wrong. If there are more, it asks also for those that contain what was typed, which finds more but does not find accents. (3) From 0.15, also with the words of the company: "norte" for "North" (MEM-2). With one equal match it is used and shown; with several, or only similar ones, it is asked, with what tells them apart. **"There is none" is said only when all the values of that field were looked at.** Otherwise (there were more, the field was left out, it is personal, or it is not known whether it is searched) it uses what was typed as it is and, without rows, says "Nothing with exactly that, and I could not look at all the values", never zero alone. A match found without looking at all is used, saying that there may be others written in another way. What Accipiter does not search, such as one letter alone, is used as it is.

## UND-2 Asking only when it matters

- **UND-2.1.** When more than one reading remains, and answering all takes at most 3 questions and a fifth of the budget [Default], all are answered. If they lead to the same answer at the precision shown, nothing is asked and the answer says so.
- **UND-2.2.** If they differ, the person sees the readings side by side with their results and chooses. A question without its consequences is asked only when answering all is too costly.
- **UND-2.3.** At most one question per turn, with options, and the most probable one marked.
- **UND-2.4.** The chosen reading serves for that conversation. Below it, "Use it always" makes it a word of that person (MEM-1.1), and it may be proposed to the vocabulary of the company (MEM-2). Until 0.15 it is not offered.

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
