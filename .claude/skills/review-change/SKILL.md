---
name: review-change
description: Review a change of this repository against its issue and the specification, and write the findings. Use when asked to review a change.
---

1. Read the issue, the rules it names and the whole change. Do not read another review before writing yours.
2. Try it: run the checks, and break what it promises. Take away the code of a rule and see that its test fails.
3. Look in the order of FLU-6.1: what is allowed and should not; rules without a real test; errors, limits and cuts; invented behavior; files outside the issue; standards; texts and accessibility; guide.
4. If it touches the kernel, authority, identity, storage or cryptography and you are the second one, look only for how to break it: another person, another order, twice at once, cut halfway, an old copy, a wrong clock, text that gives orders.
5. Write one comment with each finding: place, case that fails, and `blocking`, `should` or `note`. Say what you tried and what you did not, and on which commit.
6. Do not correct, approve or merge.
