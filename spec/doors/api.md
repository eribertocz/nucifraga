# API

## Purpose

State the only door to the engine. The screens use it as any other client.

**Depends on:** `../contracts/README.md`, `../behavior/identity.md`, `../behavior/errors.md`.

## API-1 Rules

- **API-1.1.** HTTP over TLS, JSON in UTF-8, under `/v1`; only the notice of IDN-2.9 receives a form. Described in OpenAPI 3.1; a test compares it with the routes that exist, in both directions.
- **API-1.2.** The routes are a closed list. What the screens can do and is not here does not exist.
- **API-1.3.** Creating a mission takes a key chosen by the client in `Idempotency-Key`: repeating it with the same body returns the same mission, while it is kept (RUN-1.8); with another body, `NUC_API_KEY_REUSED`.
- **API-1.4.** What changes an existing thing carries its `ETag` in `If-Match`, and is refused if it is another. Stopping, cancelling and braking never ask for it: a stop is not refused because the thing advanced.
- **API-1.5.** Progress is a stream of numbered events (`text/event-stream`, the number in `id`), with a sign of life every 15 seconds. `after` or `Last-Event-ID` continues where it was. Where streams are cut, the same address with `Prefer: wait=30` answers a list.
- **API-1.6.** Lists have a declared order, 50 items by default and 200 at most, and an opaque `next` mark that lasts 24 hours.
- **API-1.7.** Compatibility (DEL-6.4): within `/v1` things are only added; what breaks it is a new version of the API, and the projects that use it are told before. After 1.0, only a major version withdraws something, announced at least one minor version and 6 months before.
- **API-1.8.** Every answer carries `X-Request-Id`; a `traceparent` that arrives is continued (CNX-1.6). Errors follow ERR-1.8 and ERR-1.9. Except what is refused before there is a request (a broken first line, or heads or an address over their limit): 400, 414 or 431, without a body, and the connection is closed. The same if the body does not arrive in its time, 408, or if its form of HTTP is broken, or an HTTP/1.1 request has no `Host` or more than one, 400; if it is cut, there is nobody to answer. Every answer has `Date`, and `HEAD` is answered as `GET`, without the body. A known address with another method is `NUC_API_ROUTE`, 404.

## API-2 Routes

| Route | Does | Who |
|---|---|---|
| `POST /v1/missions`; `GET /v1/missions`, `/{id}` | Ask, with words or a precise reading (UND-1.5); see | Person, program |
| `GET /v1/missions/{id}/events` | Follow | Person, program |
| `POST /v1/missions/{id}/replies` | Reply; correct | Person, program |
| `POST /v1/missions/{id}/budget` | Add budget | **Person only** |
| `POST /v1/missions/{id}/stop` | Stop | Person, program |
| `GET /v1/missions/{id}/answer`, `/evidence/{e}` | Answer and proof | Person, program |
| `GET`, `POST /v1/conversations`; `PATCH`, `DELETE /{id}`; `POST /{id}/share` | Conversations; open an empty one | Person |
| `GET /v1/proposals`, `/{id}` | What awaits | Person; program, only that its own exist and how they ended |
| `POST /v1/proposals/{id}/decision` | Approve or reject | **Person only**, own address |
| `POST /v1/proposals/{id}/cancel` | Cancel | Person |
| `POST /v1/proposals/{id}/continue` | Go on, or not, with an act that the brake left half done (RUN-6.2) | **Person only** |
| `POST /v1/proposals/{id}/leave` | Leave a half as it is (APR-4.20) | Person |
| `POST /v1/removal/object` | Object to being removed (IDN-4.6) | Whoever is being removed, with their passkey |
| `POST /v1/proposals/{id}/handed`, `/outcome` | Opened or done in its module; what was seen of one `unknown` | Person |
| `POST /v1/missions/{id}/confirm` | Accept an order to operate (PLA-2.6) or a wider envelope (PLA-2.4) | **Person only** |
| `GET`, `POST /v1/mandates`; `POST /{id}/stop`, `/{id}/resume` | Mandates | **Person only** |
| `GET`, `POST /v1/watches`; `PATCH`, `DELETE /{id}` | Watches | Person |
| `GET`, `POST /v1/decisions`; `POST /{id}/notes`; `DELETE /{id}` | Decisions | Person |
| `GET`, `POST /v1/crafts`; `POST /{id}/review` | Crafts | Person; review, author |
| `GET`, `POST`, `DELETE /v1/me/words` | My words | Person |
| `GET /v1/me/sent`; `GET`, `POST /v1/me/permissions`; `DELETE /v1/me/permissions/{p}` | What left; give, see and withdraw what I allow | Person |
| `GET /v1/me/export`; `DELETE /v1/me` | Take away; delete | Person |
| `POST`, `DELETE /v1/me/join`; `POST /v1/me/join/confirm` | Make the code; undo; confirm | Person, own address |
| `POST /v1/join` | Present the code | Person, through the host |
| `POST /v1/feedback` | Useful or not | Person |
| `POST /v1/marks/verify` | Whether the AI wrote a text or a file (LAW-2.4) | Person |
| `POST /v1/signals/query` | Signals for the references in sight | Person, through the host |
| `POST /v1/signals/{s}/reply` | Seen, close with its reason, recover, answer a question | Person |
| `GET /v1/notices`; `POST /{n}/reply` | Notices, advice, what was held back; useful or not, later, no, not this subject, make it a decision | Person |
| `GET`, `PUT /v1/me/advisor` | Subjects and how often | Person |
| `POST /v1/sign-out/notice` | The provider says that a session ended (IDN-2.9) | The provider, with its signed token |
| `GET /v1/me/audit` | My own record | Person |
| `GET /v1/me/sessions`; `DELETE /v1/me/sessions/{s}`; `POST /v1/me/lost-device` | My sessions; end one; I lost a device | Person, own address |
| `GET /v1/me/shared`; `DELETE /v1/me/shared/{s}` | What I share; stop | Person |
| `POST /v1/help`; `GET /v1/admin/help`, `/{request}` | Ask for help; see what was handed over | Person; administrator |
| `POST /v1/wrong`; `POST /v1/wrong/{w}/reply` | This is wrong; answer it | Person; owner of the definition or author |
| `GET /v1/vocabulary`; `POST /v1/vocabulary` | Words of the company; propose one | Person |
| `GET /v1/modules`; `GET /v1/things?q=` | State of the modules; search any thing | Person |
| `GET`, `PUT /v1/me/signals`; `PUT /v1/signals/settings` | Turn on and off | Person; whoever can edit the thing; administrator, on the own address |
| `GET /v1/things/{reference}` | The page of a thing | Person |
| `GET /v1/map` | The thread (MAP) | Person, program |
| `GET /v1/capabilities` | What it can do for whoever asks | Person, program |
| `GET`, `PUT /v1/admin/policy`; `POST /v1/admin/brake` | Policy; brake | Administrator, person |
| `GET /v1/admin/health`, `/usage`, `/quality`, `/models`; `POST /v1/admin/models/{m}/exam`, `/exam/stop` | Operate | Administrator |
| `GET /v1/admin/quarantine`; `POST /{q}/release` | What is set apart; release it (THR-7.2) | Administrator; person, their own |
| `POST /v1/admin/drill` | Attack yourself | Administrator |
| `GET /v1/audit`; `GET /v1/audit/export`; `POST /v1/audit/verify` | Record | Auditor |
| `GET /v1/authority/chain` | Public keys of those who approve, with the signatures that link them (FMT-6.5) | A module that checks proofs |
| `GET`, `POST /v1/admin/connections`; `PATCH`, `DELETE /{c}` | Models and connections given on the screen (ADM-1.6) | Administrator, own address |
| `GET /healthz`, `/readyz`, `/v1/openapi.json`, `/.well-known/oauth-protected-resource`, `/.well-known/nucifraga-keys` | Public | — |
| `GET /signin`, `/signin/callback`; `POST /signout` | Enter and leave | Person, own address |
| `GET`, `POST /v1/me/passkeys`; `DELETE /{k}`; `POST /v1/me/recover` | Passkeys and recovery | Person, own address |
| `POST /v1/proposals/{id}/send` | Send to whoever may approve | Person |
| `POST /v1/vocabulary/{w}/review` | Approve a word of the company | Author |
| `POST /v1/conversations/{id}/lock` | Lock, while it has no message | Person, own address |
| `GET /v1/admin/passkeys`; `POST /{k}/sign`, `/{k}/cancel`, `/{k}/withdraw` | Passkeys that wait; withdrawing the lost one of a person (IDN-2.8) | Administrator |
| `GET`, `POST /v1/admin/administrators`; `POST /{p}/withdraw` | Accept and withdraw administrators | Administrator |
| `POST /v1/admin/persons/{p}/end-sessions`, `/cut`, `/return`, `/remove` | End their sessions; cut at once; let return; remove (IDN-4.6, IDN-4.7) | Administrator |
| `POST /v1/admin/forget`, `/keep`; `GET`, `POST /v1/admin/withdraw`; `GET /v1/admin/export`; `POST /v1/admin/clock` | Forget a value; keep because of a claim; what stays outside, and end it (DEL-5.2); what is of the company; confirm the date (FMT-3.7) | Administrator |
| `POST /v1/admin/mandates/stop`, `/{id}/stop` | Stop all; one | Administrator |
| `POST /v1/admin/damage`, `/configuration`, `/restore` | Sign a damage (RUN-6.3), a difference (CFG-1.4), a restore (STO-4.4) | Administrator |
| `POST /v1/admin/replace/cancel` | Cancel an `enroll --replace` | Whoever APR-4.18 says, with their passkey |
| `GET`, `POST /v1/admin/programs`; `DELETE /{p}` | Programs and their class | Administrator |
| `POST /mcp` | Door for agents, if it is on (MCP) | Program |
| `POST /v1/secrets/{use}` | Seal a secret for a module (CAP-4.4) | Person, own address |

- **API-2.1.** Scopes for programs: `nucifraga:ask`, `nucifraga:read` and `nucifraga:authority`, which only reads the chain of keys (FMT-6.5). `ask` includes preparing a change, not approving it: there is none for that.
- **API-2.2.** Only from the own address: approving or rejecting a proposal, saying how an `unknown` ended, going on after the brake, accepting an order to operate that names something `reserved`, granting and resuming mandates, making, confirming or undoing a join, objecting to being removed, exporting, deleting, permissions, locking, secrets, passkeys and recovery, and everything of `/v1/admin`. From a host they answer `NUC_PCE_OWN_ADDRESS`. Cancelling a proposal and stopping a mission or a mandate can be done from anywhere.

## Codes

`NUC_API_ROUTE`, `NUC_API_BODY`, `NUC_API_VERSION`, `NUC_API_STATE_CHANGED`, `NUC_API_TOO_MANY`, `NUC_API_KEY_REUSED`, `NUC_API_INTERNAL`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same creation sent 3 times | One mission | API-1.3 |
| 2 | The connection is cut at event 40 | Continues at 41, none lost or repeated | API-1.5 |
| 3 | A program tries each route marked "Person only" | Refused in all | API-2.1, APR-2.1 |
