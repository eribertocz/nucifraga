# Hand-over

Rewritten whole on closing each version, in one page (FLU-7.3).

## Released

**0.1.0, Foundations,** published on 2026-12-31, marked as a pre-release. Its tag is `v0.1.0`, on the commit `7357787`: 14 signed files and the
image `ghcr.io/eribertocz/nucifraga:0.1.0`, which is public. It is installed, checked, backed up, restored and withdrawn; nobody signs in.

Its author downloaded it and checked every sum and signature, and followed the guide on Linux x86-64: install, start, probe,
backup, rehearsal, restore and withdraw. All went well.

## What comes

0.2, Record: `plans/0.2.md`, **a draft that nobody has approved.** Its first work is to close the ten points of "To decide before the
issues". None of its nine issues is open. The maintainer approves the plan and gives the day.

Open from before, and all inside that plan: #95, #115, #122, #128 and #131. #1 is the request of `ornis`, already answered.

## Neighbors

`spec/roadmap.md`, RDM-1.10. 0.2 needs none. Seen on 2026-12-29: Ornis 0.2.3, Mergus 0.9.1, Menura 1.8.0, Accipiter 0.9.0, Ceyx 0.4.0.

## Requests to the modules

`spec/requests.md`: all answered. The format FMT-6 is awaited by Ornis, Mergus, Accipiter and Ceyx, and is published in 0.5.

- **`pauta-spec`, change 2,** proposes the mark of personal data in the definitions. It waits for the maintainer to merge it.
- **Mergus:** the maintainer has a text with 14 points on its stores, to give to its session, which asks them for each one.

## Decisions pending

`spec/decisions/open.md`. The maintainer chooses the models and the spending, before 0.7, and the trial of RDM-1.11, on closing 0.3.

## Things to know of the host

- A closed and reopened change may show an old answer: it is merged only with the last commit green.
- The machines of macOS are few. A whole run takes about an hour, and each job is cut at 30 minutes.
- A release needs a green rehearsal on the very commit of the tag, and it starts by itself only if that commit changes a file of the release.
  So the change of `SECURITY.md` is merged the last (CIN-2).
- The signature waits in the environment `release` until the maintainer approves it.

## Not proved

- The guide by hand on macOS and Windows, in a container and as a service of the system. Their programs pass the tests of the CI.
- The times of a backup of 10 GB on macOS and Windows: they are estimates.
- What `spec/` marks as [To verify] or [Target], and row 1 of `spec/decisions/open.md`.
