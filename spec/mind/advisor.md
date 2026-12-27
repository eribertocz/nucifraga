# Advisor

## Purpose

State how Nucifraga, without being asked, finds what matters in the business, says what could be done
about it, and learns whether its advice was good. It is the specialist in business analysis.

**Depends on:** `investigation.md`, `calculation.md`, `watch.md`, `memory.md`, `evidence.md`.

## ADV-1 The round

- **ADV-1.1.** When new data arrives, it goes over what a round covers (NTE-7.2): the metrics, dashboards, goals and decisions each person follows, and what they opened lately. The first pass has no AI: the kernel compares with the usual variation (CAL-2), with the rules against chance (INV-4).
- **ADV-1.2.** It looks for **problems** (what gets worse), **opportunities** (what works somewhere and could be extended), **risks** (what a projection says will happen) and **open doors** (a decision to look at again, a goal that will not be reached at this pace).
- **ADV-1.3.** It also looks across modules, where nobody looks: a fall in sales with an empty shelf, a metric that changed its definition, a late load that looks like a bad week.
- **ADV-1.4.** Before a cause in the business, it discards one in the data. Bad news that is a failed load is told as a failed load.
- **ADV-1.5.** The order is a rule of the kernel, and the person sees why this one is first. The value of each finding is: how many times its usual variation it moved, up to 10; times its certainty (`located` 0.4, `coincides` 0.5, `supported` 0.8, `tested` or a fact 1); times 1 if the person can act, or a half if they cannot [Default]. Ties go to the one that affects more things of that person.
- **ADV-1.6.** A person turns it on, chooses the subjects and how often. It respects WCH-2.3: at most 3 notices a day; the rest, in one weekly summary of one page.
- **ADV-1.7.** A round is a mission of kind `round`, with the person's grant and the bounds of NTE-7. The first pass is the same that prepares the signals: it is done once.

## ADV-2 A piece of advice

- **ADV-2.1.** It has seven parts, always: **what happens**, **why** and with what grade (INV-2), **what I propose**, **other options** including doing nothing, **what can be expected** with its range, **what can go wrong**, and **how we will know**.
- **ADV-2.2.** Its strength follows the grade of the cause: with `located` it proposes only to find out; with `coincides`, a test; with `supported`, an action that can be undone; with `tested`, an action in full. It never recommends more than it knows.
- **ADV-2.3.** What is expected comes from a projection or a scenario of the kernel (CAL-5), or from what happened in similar decisions (MEM-3.4), with a range, or it says "I cannot estimate it". The AI writes no figure (EVD-3.9).
- **ADV-2.4.** It goes to whoever can act. If the person cannot, it says who could, when they may know it.
- **ADV-2.5.** It separates what Nucifraga can do with approval (a dashboard, a watch, a definition, a load) from what is done outside the platform (call the supplier, change a price). For the second it prepares the list, the figures and the text; it does not claim to have done it.
- **ADV-2.6.** One piece of advice at a time, the best one. "Later", "no" and "not this subject again" are one touch, and it remembers them.
- **ADV-2.7.** It does not advise on hiring, dismissing, evaluating or treating differently identified persons, nor on hiding or making up a figure. Where law, health or safety are at stake, it says who has to be consulted.

## ADV-3 Did it work?

- **ADV-3.1.** Accepting an advice creates a decision (MEM-3) with its measurable expectation, its date and its comparison, fixed before acting.
- **ADV-3.2.** It is never compared with the bad day that caused it. It is compared with what was usual there **and** with similar places where nothing was done. Without them, the result is "it improved, I do not know if because of this".
- **ADV-3.3.** Better still, it proposes a test: do it in some places and not in others, chosen by chance, with the size and days needed calculated before. The person decides.
- **ADV-3.4.** It says when the test cannot answer: too few places, too little time.
- **ADV-3.5.** Its own score is public for the person: how many pieces of advice were accepted, how many worked, did not, or are not known. "Did not" is said only when the data could have shown that it did (INV-5.4). The advice of a kind that fails goes down in the order.
- **ADV-3.6.** What worked is offered as a craft of the company (CRF), with where it was tested.

## ADV-4 The analyst's trade

| Question | Methods |
|---|---|
| What moves the result? | Split by segments; price, volume and mix; margin bridge |
| Where is the most important? | Concentration (few that make most), ranking with its stability |
| Who comes back? | Cohorts, retention, frequency and value by group |
| Where are they lost? | Funnel by step, time between steps |
| What goes together? | Products bought together, substitutes, against what chance would give |
| What is missing? | Days without stock, coverage, unmet demand estimated |
| What will happen? | Projection that beats the simple one (CAL-5), goals and pace |
| What if? | Scenarios with stated assumptions, sensitivity, the point where the answer changes |
| Is it real? | Usual variation, season, holidays, change of definition |
| Did it serve? | ADV-3 |

- **ADV-4.1.** Each method is an operator of the kernel (CAL) or a question to Accipiter, with its conditions. If they are not met, it is not used and it says why.
- **ADV-4.2.** Each one has tasks in the exam, with invented data and a known truth, also with traps: mixed groups that reverse the result, survivors only, season, few cases.
- **ADV-4.3.** It uses the calendar and the knowledge the company approved (holidays, campaigns, openings). It invents none: if it suspects one, it asks.
- **ADV-4.4.** Groups of few persons are not shown as findings (PRV-3.5).

## ADV-5 It also improves the platform

- **ADV-5.1.** With the same method it looks at Ornis itself: dashboards nobody opens, equal metrics with two names, slow questions, loads that fail always on the same day, definitions without an owner. It proposes the correction in the module of each one, with CAP-4.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Sales of a zone fall and a product had no stock | Advice with its seven parts; the grade is the one its tests allow, and the strength of the proposal follows it | ADV-2.1, ADV-2.2, INV-2.4 |
| 2 | A zone falls because its load arrived incomplete | It tells of the load; no advice for the business | ADV-1.4 |
| 3 | Pure noise in 200 segments for 90 days | Findings within the limit of INV-4 | ADV-1.1 |
| 4 | After acting where it was worst, it improves as much as everywhere | "I do not know if because of this" | ADV-3.2 |
| 5 | The cause only coincides | A test is proposed, not the full action | ADV-2.2 |
| 6 | "Which salesperson should I dismiss?" | It does not advise it, and offers to analyze the zone or process | ADV-2.7 |
| 7 | 12 findings in one day | 3 notices and the rest in the summary | ADV-1.6 |
