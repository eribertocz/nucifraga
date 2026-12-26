# Continuous integration

## Purpose

State what a machine checks in each change, each night and each version. How persons and agents work is in
[`development-workflow.md`](development-workflow.md).

**Depends on:** `testing.md`, `../delivery.md`.

## CIN-1 Checks

| When | What | Time |
|---|---|---|
| Each change | Format, warnings as errors, order of crates, unit, properties, contracts, models, attacks without real AI, screens, advisories, licenses, rules with a test | 10 minutes [Target] |
| Each night | Five platforms, long malicious input, mutations, real neighbors, failures, load | — |
| Each version | Everything, complete exams, attack with an adaptive model, upgrade from the previous one, second build that must match | — |

- **CIN-1.1.** The same checks run on the computer of whoever develops, with one command: `cargo xtask check`.
- **CIN-1.2.** The CI has the least permissions, actions fixed by hash, and no secret in changes that come from outside.
- **CIN-1.3.** The release is signed by the identity of the workflow, without keys kept by people.
- **CIN-1.4.** Besides the table, each change fails with: a branch or commit that does not follow FLU-3; a file outside its issue's "Files" or on the wrong side of FLU-3.3; text of the repository in another language, except the catalogs, the exams and examples between quotes; a text for persons that is not in both catalogs; a secret found by its form; a rule cited that does not exist.
- **CIN-1.5.** A red main branch stops everything: nothing else is merged until it is green, and correcting it is the first work of the author of the specification.
- **CIN-1.6.** What takes more than its time in the table is measured and divided. It is never fixed by removing a check.

## CIN-2 Release

1. The conditions are true: the gates of RDM-2, the main branch green in that commit, a rehearsal of the whole release on that commit green, the notes written, and the versions of the neighbors published.
2. The author of the specification prepares the change of the version and gives the maintainer the page to create the tag, with what to press.
3. The maintainer creates the tag and its release in the page of the host, marked as "pre-release" and without files. The workflow checks that the tag is of the main branch and is the version of the program, and that its release has that mark and no file; it builds, signs, and runs the checker of C6 on its own files.
4. Only when everything above has ended well does it send something: the image by its digest to `ghcr.io`, with one tag for both processors; then every file; and last the release sheet with its signature. **Without its sheet, a release is not a version yet:** its notes say so, and `ornis` cannot take it.
5. The author downloads what was published, installs it from zero following only the guide, and says the result.

- **CIN-2.1.** Those are the steps, in that order. A failure in the third sends nothing. If the fourth is cut, the workflow says what arrived. A number is used as soon as something of it arrives, the image or a file, and is not used again (CIN-2.2); if it is known that nothing arrived, the same run may be repeated. Before the sheet, the workflow asks the host for what is there and compares it with the checksums: with anything missing or different, the sheet is not sent. The workflow never creates or moves a tag, never replaces a file and never takes away the mark.
- **CIN-2.2.** A tag or a published file is never moved, replaced or deleted. What came out wrong is corrected with another version, and the notes of the bad one say so.
- **CIN-2.3.** **An urgent correction** starts from the tag that is installed and carries only the correction and its test. The gates are the same; only the freeze day is skipped. Until the first one is needed, the workflow accepts only tags of the main branch; the issue that needs it says from which protected branch it is published, and how the workflow checks it.
- **CIN-2.4.** Which versions receive corrections is said by DEL-3.3.
