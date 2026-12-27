# Investigation

## Purpose

State how Nucifraga looks for causes as a good investigator does: suspects in order, tests that
can prove them wrong, and no more certainty than the evidence allows.

**Depends on:** `calculation.md`, `evidence.md`, `understanding.md`, `../connections/README.md`.

## INV-1 Method

- **INV-1.1.** The order is fixed: confirm that the fact is true; ask whether the data is to blame; locate the change; propose causes; try to refute them; conclude.
- **INV-1.2.** **The data first.** Before any business cause: is the data complete and on time; did a load fail; did a definition change between the periods; is the period comparable (days, holidays, partial)? If one explains the change, it is the answer.
- **INV-1.3.** **Is it a change at all?** The movement is compared with the usual variation of that same series. If it is within it, the answer is "this is normal variation", and no cause is sought unless the person insists.
- **INV-1.4.** **Where.** The change is split exactly among segments and among volume, mix and rate (CAL-3). The parts always add up to the whole.
- **INV-1.5.** A total that moves one way while its parts move the other is always reported (the mix hides it).

## INV-2 Hypotheses

- **INV-2.1.** Each hypothesis states: what would be seen if it were true, what would be seen if it were false, and the test that separates both. One without a possible refutation is not admitted.
- **INV-2.2.** Tests that eliminate more hypotheses for less cost go first.
- **INV-2.3.** At most 12 open hypotheses. Those discarded are kept with their reason.
- **INV-2.4.** **Grades of a cause:**

| Grade | Requires | It says |
|---|---|---|
| `located` | An exact split | "The fall is in the north" |
| `coincides` | It happened together, in time and place | "Coincides with" |
| `supported` | It also came first, is greater where the exposure is greater, is absent where it was not exposed, and survived the challenger | "Probably because of" |
| `tested` | A planned comparison with a comparable group | "Caused by", with its interval |

- **INV-2.5.** The kernel assigns the grade from which tests passed. The model cannot raise it.
- **INV-2.6.** **A comparable group is shown to be so.** Who is compared with whom is fixed before the result is seen, and by chance where the person can choose (ADV-3.3). Without chance, the two moved together before the change, over as many periods as the size of the test asks (ADV-4), and what is compared is how much each one changed, not where each one is. If they did not move together, the grade stays `supported`.

## INV-3 The challenger

- **INV-3.1.** A role with its own request, which receives the evidence and not the arguments, tries to refute each cause above `coincides`: another cause, a selection effect, a change of mix, chance.
- **INV-3.2.** It asks for tests; it does not vote. Only the result of a test changes a grade.
- **INV-3.3.** It SHOULD use a different model from the investigator when two are qualified.

## INV-4 Not being fooled by chance

- **INV-4.1.** Whoever looks in hundreds of places always finds something. The kernel counts every segment and hypothesis examined, and demands more evidence the more that were examined (CAL-4.2).
- **INV-4.2.** The answer says how many places were examined.
- **INV-4.3.** Where the data allow, a finding made in one part of the data is confirmed in another part not used to find it.
- **INV-4.4.** **Looking again adds up.** The limit of CAL-4.2 holds for everything told over time about what is looked at again and again (rounds, watches, signals), and not only for each look. The procedure, of those that control the false findings of a sequence, is chosen with a simulation in `models/` before it is built [To verify].

## INV-5 Ending

- **INV-5.1.** It ends when the change is explained to the person's need, when no available test can change the conclusion, or at its budget.
- **INV-5.2.** The conclusion has: what happened; where; the best supported causes with their grade; what was ruled out; what remains unexplained, as a figure; and what datum would decide it.
- **INV-5.3.** "I could not find the cause" is a valid result, with what was discarded.
- **INV-5.4.** **Nothing found is not nothing there.** Before a cause is discarded, or something is said not to have worked, the kernel calculates how large an effect the data could have shown. If that is larger than what would matter to the person, it says that there is not enough data to know, never that it is not the cause or that it did not work.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Sales fell because Sunday's load failed | That is the answer; no business cause | INV-1.2 |
| 2 | Pure noise in 200 segments | No cause in at least 95 % of the runs | INV-1.3, INV-4.1 |
| 3 | The rate rises in every region and falls in total | Mix reported | INV-1.5 |
| 4 | Two events on the same day | Both `coincides`; says what would separate them | INV-2.4 |
| 5 | The model writes "caused by" with grade `coincides` | Refused by the verifier | EVD-3.5 |
| 6 | A test with a group that was not moving with the other before the change | The grade stays `supported` | INV-2.6 |
| 7 | Pure noise looked at every day for 90 days | Of all that was told, false findings within the limit, not only of each day | INV-4.4 |
| 8 | A real effect too small for the data there is | "There is not enough data to know" | INV-5.4 |
