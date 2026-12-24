---
name: implement-issue
description: Implement one issue of this repository, from reading it to opening its change. Use when asked to implement or fix an issue.
---

1. Read the issue. It must have its rules, "Read", "Files", tests and what it waits for (FLU-4). If something is missing or not merged, comment and stop.
2. Read `spec/02-principles.md`, `spec/engineering/standards.md` and the files under "Read".
3. Create `issue-<number>-<name>` from the newest main branch.
4. Write the tests of each rule, with its identifier in the name, and see them fail.
5. Write the least that makes them pass. Send the work after each step that passes.
6. A doubt that can be seen from outside: open a defect of the specification with the case and its readings, and leave that part (FLU-5.2).
7. If another file is needed, comment and stop.
8. Run the checks of `AGENTS.md` until all pass. Never weaken one.
9. Open the pull request of the issue, with `gh api repos/{owner}/{repo}/pulls -f title=... -f head=<branch> -f base=main -F body=@<file>` alone in its command, and its template filled in: rules and tests, internal decisions, what was not proved.
10. Answer the review with new commits. Never merge, approve or tag. End with one line: the change, or what blocks it.
