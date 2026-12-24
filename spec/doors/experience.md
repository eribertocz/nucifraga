# Experience

## Purpose

State what a person lives when using Nucifraga, on any screen.

**Depends on:** `pieces.md`, `../mind/evidence.md`, `../kernel/approval.md`.

## XPR-1 Principles

- **XPR-1.1.** Three questions are always answered at a glance: what it understood, how sure it is, and what changed (nothing, unless it says so).
- **XPR-1.2.** The answer first; the detail one touch away; the technical part two.
- **XPR-1.3.** It speaks as a good colleague: short, without flattery, without "I think" for what is a fact, and without pretending to be a person.
- **XPR-1.4.** The conversation is not the only way. What is better seen or touched (choose, compare, approve) is shown as such, not as text.
- **XPR-1.5.** It is always clear what the AI wrote and what the kernel states.
- **XPR-1.6.** Before the first question, and at the head of each conversation, it says "You are talking to an AI". What is exported or shared and was written by the AI says so.

## XPR-2 An answer

- **XPR-2.1.** Order: what was understood, the conclusion in one sentence, the figure with its date, the causes with their grade, what was ruled out, what is not known, what can be done.
- **XPR-2.2.** Each figure opens its proof without leaving the place.
- **XPR-2.3.** The certainty is said with a word and a shape, always the same four, those of INV-2.4; never with a percentage that nobody measured.
- **XPR-2.4.** At most three next steps are offered, chosen by the kernel among those the person may do.

## XPR-3 While it works

- **XPR-3.1.** In 1 second it shows that it began; then each step in plain words ("checking if the loads arrived"), with what it already found.
- **XPR-3.2.** The person can stop, correct or add at any time, and leave: it goes on and tells when it ends.
- **XPR-3.3.** What is not verified yet is not shown as an answer. Partial findings carry that name.
- **XPR-3.4.** If it will take more than 30 seconds, it says how much, from earlier similar missions, or says it does not know.

## XPR-4 Approving

- **XPR-4.1.** The proposal is one sheet: what will change, before and after, who it affects, how to undo it, and the reason written by the AI, apart.
- **XPR-4.2.** "Approve" and "Do not approve" have the same size; neither is chosen beforehand. No countdown presses anyone to decide.
- **XPR-4.3.** Not approving asks for no reason. If one is given, it learns for that person (MEM-1).

## XPR-5 For everyone

- **XPR-5.1.** Spanish and English complete from the first version, also in codes, dates and figures; the answer goes in the person's language.
- **XPR-5.2.** WCAG 2.2 AA: everything with the keyboard, with a screen reader, at 400 % zoom, without depending on color, movement or sound. Progress is announced without interrupting.
- **XPR-5.3.** From 320 pixels wide, on a phone, with the same functions.
- **XPR-5.4.** A new person obtains a useful answer in less than 2 minutes, without reading a manual [Target].
- **XPR-5.5.** The first time, it offers three questions that it already knows it can answer for that person.
- **XPR-5.6.** The empty state, the error, the slow and the "you may not" of each screen are designed, not left over.
- **XPR-5.7.** **Numbers and dates follow the format of the person,** which is not the same as the language: that of the host (`formats`) or, on the own address, one of the same list as Ceyx, chosen once. An exported file says which one it uses. A number that the person types and that could be read in two ways is shown as it was understood, and asked if the format does not decide it. A question in a language that is not served is answered in that of the screen of the person, and it says so.
- **XPR-5.8.** **A session does not end by surprise.** Two minutes before it ends without use, it says so, also to a screen reader, and one act lengthens it, up to the longest one. Reading and moving through the page count as use. What was being written is kept in that page and is there after signing in again as the same person; another person never sees it. Whoever is asked to type the name of a target (APR-5.2) may paste it.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | 5 persons who are not technical say what is a fact and what is a supposition | All 5 | XPR-1.5, XPR-2.3 |
| 2 | Complete a mission and an approval with keyboard and screen reader only | Possible | XPR-5.2 |
| 3 | Close the browser halfway | On return, everything is there | XPR-3.2 |
