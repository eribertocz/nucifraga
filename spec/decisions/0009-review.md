# 0009 What the review of 2026-12-23 changed

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Programs:** `models/signed_authority.py`, `models/what_must_fall.py`, `models/recovery_key.js`.

Five reviewers who had not written the specification read it whole, each with one question: does it
contradict itself; is what it says of Mergus, Menura and Accipiter true today; the same of Ceyx and
`ornis`; how would it be broken; and could it be built without guessing. The five repositories had
changed that day.

## What was wrong and mattered

| Fault | Correction |
|---|---|
| The same signature served again when the target returned to the same state | It is bound to one proposal, serves once and expires (APR-4.15) |
| Whoever controls the sign-in provider could name themselves administrator and lower protections | Another administrator has to accept them (APR-4.16) |
| What a person pasted counted as their order | It is data (PLA-1.6) |
| The approval sheet could be put inside another page | It cannot be framed (THR-4.3) |
| Impact hidden by permissions was not told | "At least 3", and high risk (APR-3.4) |
| A mandate could not run: its permission was destroyed before | It has its own grant (MND-1.4, IDN-3.8) |
| No kind of mission served to operate the modules | `operate` (RUN-1.2, PLA-2.6) |
| It was not said who calculates the signals, nor with which permission | NTE-7 |
| One person could silence a signal for everybody | NTE-5.6, NTE-6.1 |
| "Platform" was a second console of Accipiter, against PRI-25 of Ceyx | The screens are of Ceyx (THG-1.2, REQ-4.13) |
| Hashes, seals, storage and types were not fixed | `architecture/formats.md`, PLA-5 |
| Nothing said how it is operated or recovered | `engineering/operations.md` |
| Versions of weeks, when the other modules allow five days | 22 smaller ones before 1.0 (RDM-1.7) |
| In an installation of `ornis`, Ceyx would not let Nucifraga in | REQ-4.12 |

## What the second reading found

Two new reviewers read the corrections. The first version of `signed_authority.py` proved less than it
said: it never used the bond to the proposal, and nobody was ever accepted in it. It was written again,
and now each protection has a run without it that fails. They also found, and it is corrected:

| Fault | Correction |
|---|---|
| The service could invent a recovery | The code is made in the browser and signs by itself (APR-4.14) |
| Whoever had the storage could delete the withdrawal of a passkey or the end of a mandate | Seals cover them too (FMT-4.3, FMT-4.6) |
| In five ordinary cases nobody could sign ever again | APR-4.17, APR-4.18 |
| "Once" prevented acts of two steps and repeats after a cut | Each call once (APR-4.15) |
| An already signed act could be used after "Cancel" | The signature is the last act (APR-4.19) |
| An administrator who left was still accepted | APR-4.16 |
| The model could widen an order to operate | PLA-2.6 |
| One damaged byte left everything in only reading for a year | RUN-6.3 |
| What was deleted could be read for one more day | STO-3.7 |

## What is still not proved

The key derived from the recovery code works in Chromium (`models/recovery_key.js`); Safari and Firefox
are to be tried [To verify, 0.3]. That the provider gives the token that is needed (REQ-5.1). Everything about persons depends on it, and
so it is tested before writing code.
