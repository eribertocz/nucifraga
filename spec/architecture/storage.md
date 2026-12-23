# Storage

## Purpose

State what Nucifraga keeps, where, for how long, and how it stays consistent, private and
portable without a database server.

**Depends on:** `../behavior/privacy.md`, `../behavior/audit.md`.

## STO-1 One model, two places

- **STO-1.1.** Storage is a local directory (`storage.path`) or an S3-compatible object store (`storage.s3`), exactly one of both. Both behave the same through one port, and both pass the same test suite.
- **STO-1.2.** A **blob** is written once, named by the SHA-256 of its stored bytes, and never changed. A **stream** is a list of numbered events; event `n+1` is created only if it does not exist and `n` does. Everything that is true is in one of these two. A third shape, the **mark**, can be replaced and is worth nothing as truth: leases and signs of life (RUN-2.1).
- **STO-1.3.** On an object store, "only if it does not exist" is a conditional write. A store without conditional writes is refused at start with `NUC_STO_NOT_CONDITIONAL`.
- **STO-1.4.** On a local directory, a file is written beside its place, flushed, and linked into place exclusively; its directory is flushed after. A lock file held by the process allows one replica only. The commands that act on a running service (`backup`, `brake`, `sessions`, `aliases`, `enroll`) reach it by a local socket that only its operating system user can open.
- **STO-1.5.** Indexes and lists are built from streams, are kept as a cache, and can be deleted at any time without losing anything.
- **STO-1.6.** Events without effect may be written together, at most 200 ms apart [Default]. An intent, an approval and an outcome are written at once and confirmed before going on.
- **STO-1.7.** A stream over 500 events [Default] gets a checkpoint, a blob from which reading starts. A checkpoint can always be built again from the events.

## STO-2 What is kept

| Stream | Content | Kept [Default] |
|---|---|---|
| `person/<p>` | Preferences, grant, wrapped data key | Until removed |
| `conversation/<c>` | Messages and references to missions | 180 days after the last use |
| `mission/<m>` | Events, plan revisions, labels, evidence references | As its conversation |
| `proposal/<x>` | The change, rehearsal, decision and outcome | 400 days |
| `mandate/<d>` | Terms, uses, end | 400 days after its end |
| `watch/<w>` | Condition, checks, findings | 400 days after its end |
| `decision/<e>` | Choice, reason, prediction, outcome | Until its owner removes it |
| `craft/<k>` | Versions, tests, approvals | Until withdrawn |
| `vocabulary` | Approved words of the company | Until changed |
| `seals` | The seals of all the chains (FMT-4.3) | Always |
| `audit/<replica>` | The audit chain | 400 days; what expires leaves its checkpoint (FMT-4.4) |
| `authority` | Who may do what (FMT-4.6) | Always; removals, as the oldest backup |
| `sessions` | Hash of each session, person and end | Until its end |
| `usage/<day>` | Consumption by person and role | 400 days |
| `models` | Exams and assignment of roles | Always |
| `egress/<day>` | What left, to whom and of which class | 400 days |
| `signals/<p>` | What each person saw, closed or turned off, and why | 400 days |
| `signals/things` | Switches of authors and administrators; what was answered for a thing (NTE-2.4) | Until changed; answers, 90 days |
| `quality/<day>` | Totals by kind of signal, notice and answer | 400 days |
| `aliases` | Joined and separated accounts | Always |

- **STO-2.1.** Values obtained from a module are kept in evidence blobs for 30 days [Default], so that a conversation can be reread. Afterwards only the receipt, the question and the hash remain, and the answer offers "ask again".
- **STO-2.2.** A result larger than 1 MiB [Default] is never kept: its receipt is, and it is asked again when needed.
- **STO-2.3.** Prompts and raw model outputs are not kept, only their hashes and sizes, unless an administrator turns on a diagnostic record for a stated person who accepts it, for at most 7 days.

## STO-3 Encryption

- **STO-3.1.** Every blob and event with content of a person is encrypted with AES-256-GCM under a data key of that person. The data key is stored wrapped by the installation key, a secret file.
- **STO-3.2.** Nonces are 96 random bits. A data key encrypts at most 2^32 items, then a new one begins; old ones still read.
- **STO-3.3.** The associated data of each encryption names the stream and the number, so that an item moved to another place does not open.
- **STO-3.4.** Rotating the installation key wraps every data key again and rewrites no content.
- **STO-3.5.** Removing a person destroys its data keys: its content becomes unreadable at once, while chains of hashes stay valid. Backups that have not expired can still open it (STO-4.4).
- **STO-3.6.** **What belongs to the company** is encrypted with a key of the company, not of the person: from its approval, the exact calls, the impact and the outcome of each change; shared decisions; approved words and crafts. The person is told so before approving or sharing.
- **STO-3.7.** Each conversation, and each grant of a proposal or a mandate, has its own key, wrapped by that of the person. Deleting or ending it destroys that key at once, although the encrypted bytes take a day to go.

## STO-4 Backup, restore, upgrade

- **STO-4.1.** `nucifraga backup` writes a consistent copy while the service runs: it lists every stream up to an instant and copies the blobs they name. It holds no secret.
- **STO-4.2.** `nucifraga verify-backup` checks every hash, number and chain, opens no connection and writes only temporary files.
- **STO-4.3.** After a restore, Nucifraga starts in `read_only`. Every open approval is void and every mandate is paused; the grants of persons are asked again; an administrator signs the policy again, seeing what differs; every `change` with an intent and no outcome is resolved by RUN-3.3 and RUN-3.4. A restore never repeats an effect.
- **STO-4.4.** A restore takes the last `authority` from beside the outside seals (FMT-4.6), or from a file that is checked against them: persons, deleted conversations, withdrawn passkeys and ended acceptances do not return. If neither can be had, it says so and does not open to persons; it continues only by APR-4.18.
- **STO-4.5.** Every event names its schema version. A release reads the events of its own and the previous minor version. Old events are never rewritten: they are converted when read.
- **STO-4.6.** The previous version does not read new state: `downgrade` is `restore_only`.
- **STO-4.7.** **A restore is not a cut.** It writes a signed record that names the last outside seal and the interval that is missing, and `audit verify` always shows it. A chain that is behind the outside seals without that record is reported as cut.

## Codes

`NUC_STO_NOT_CONDITIONAL`, `NUC_STO_LOCKED`, `NUC_STO_DAMAGED`, `NUC_STO_REMOVALS_MISSING`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same scenario on a directory and on an object store | The same events, byte for byte except nonces and what depends on them: encrypted texts and their hashes | STO-1.1 |
| 2 | Power cut simulated between each write and flush | Every stream opens; the last event is whole or absent | STO-1.4 |
| 3 | Two writers create event 8 | One succeeds, the other reads and decides again | STO-1.2 |
| 4 | Delete every index | Rebuilt; the same lists | STO-1.5 |
| 5 | Remove a person, then read its blobs with full access to storage | Unreadable; the audit chain verifies | STO-3.5 |
| 6 | Restore a backup taken with an approval open | The approval is void, nothing executes | STO-4.3 |
