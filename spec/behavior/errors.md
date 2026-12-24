# Errors

## Purpose

State how something that went wrong is told.

**Depends on:** `../README.md`.

## ERR-1 Rules

- **ERR-1.1.** Every error has a stable code, a class, a sentence for the person, what they can do, whether it is worth repeating, and a number to look for it.
- **ERR-1.2.** Classes: `invalid`, `not_signed_in`, `not_allowed`, `not_found`, `conflict`, `limit`, `unavailable`, `refused_by_model`, `internal`.
- **ERR-1.3.** The sentence says three things without technical words: what happened, what did **not** happen, and what to do. "I could not publish. Nothing changed. Somebody edited the dashboard: look at it again."
- **ERR-1.4.** Never shown: internal paths, texts of other systems without their label, or whether something hidden exists.
- **ERR-1.5.** An error never becomes an empty answer or a zero.
- **ERR-1.6.** The code of a module is kept with its name, inside that of Nucifraga. The contract says the form of that name and not the list of modules, so that a new module changes no contract (ARC-2.6).
- **ERR-1.7.** Every code is in a generated list with its cause and its remedy, in Spanish and English. One without them does not pass CI.

- **ERR-1.8.** The class decides the answer of HTTP, and an answer of HTTP never says more than the class:

| Class | HTTP | Repeat it? |
|---|---|---|
| `invalid` | 400; 413 if too large | No |
| `not_signed_in` | 401 | After signing in |
| `not_allowed` | 403 | No |
| `not_found` | 404, also for what may not be seen | No |
| `conflict` | 409; 412 if the state named is another | After reading again |
| `limit` | 429 with `Retry-After` | Yes, then |
| `unavailable` | 503 with `Retry-After` | Yes |
| `refused_by_model` | 422 | With other words |
| `internal` | 500 | Once |

In `retry`: `limit`, `not_signed_in` and `conflict` say `after`; `unavailable` and `internal`, `yes`; the others, `no`.
`Retry-After` is what is left of the limit; for `unavailable`, 5 seconds [Default].

- **ERR-1.9.** The body is `nucifraga.error`: `code`, `class`, `message`, `did_not_happen`, `what_to_do`, `retry`, `request_id` and, if it comes from a module, `module` and `module_code`. The list of codes is `../reference/codes.md`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Accipiter answers with an error in the middle of an answer | The claim is an unknown, with its reason | ERR-1.5 |
| 2 | An error after an uncertain change | It says that it is not known whether it changed, and where to look | ERR-1.3, RUN-3.4 |
