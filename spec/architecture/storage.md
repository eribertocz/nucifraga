# Storage

## Purpose

State what Nucifraga keeps, where, for how long, and how it stays consistent, private and
portable without a database server.

**Depends on:** `../behavior/privacy.md`, `../behavior/audit.md`.

## STO-1 One model, two places

- **STO-1.1.** Storage is a local directory (`storage.path`) or an S3-compatible object store (`storage.s3`), exactly one of both. Both behave the same through one port, and both pass the same test suite.
- **STO-1.2.** A **blob** is written once, named by the SHA-256 of its stored bytes, and never changed. A **stream** is a list of numbered events; event `n+1` is created only if it does not exist and `n` does. Everything that is true is in one of these two. The wrapped **keys** (FMT-5) are the only thing that can be replaced and destroyed for ever; the stream names them by their path. Another shape, the **mark**, can be replaced and is worth nothing as truth: signs of life (STO-1.12).
- **STO-1.3.** On an object store, "only if it does not exist" is a conditional write. A store without conditional writes is refused at start with `NUC_STO_NOT_CONDITIONAL`.
- **STO-1.4.** On a local directory, a file is written in the same folder with the name `.tmp-<random>`, flushed, and linked into place exclusively; the temporary name is removed and the folder flushed [To verify on Windows]. A folder that is made is flushed in the one above it, up to the storage. A blob and a key are on disk before the event that names them. Names that begin with `.tmp-` are ignored by every reader and deleted at the next start. A file system without hard links is refused at the start.
- **STO-1.5.** Indexes and lists are built from streams, are kept as a cache, and can be deleted at any time without losing anything.
- **STO-1.6.** Events without effect may be written together, at most 200 ms apart [Default]. An intent, an approval and an outcome are written at once and confirmed before going on.
- **STO-1.7.** A stream over 500 events [Default] gets a checkpoint, a blob from which reading starts, and which can always be built again from the events. **`authority`, `removals`, `proposal`, `mandate` and `uses` have none:** they are short, and a false checkpoint would change who may do what without touching any event.
- **STO-1.8.** The commands that act on a running service (`brake`, `sessions`, `aliases`, `persons`, `enroll`, `withdraw`, and `support` for its log lines) reach it by a local socket, `socket` in the storage directory or, with an object store, in that of `cache.path`; on Windows, a named pipe. Only its operating system user can open it. If the path is longer than the system admits, `serve` says so and does not start. Without a service running they end with code 6, except `support`.
- **STO-1.9.** **One replica in a directory.** What counts is the exclusive lock of the operating system on the file `lock`, which ends with the process, and not that the file exists; it is never deleted, moved or replaced. A second replica ends with `NUC_STO_LOCKED`.
- **STO-1.10.** **Room for the last acts.** In a directory, a file `reserve` of 64 MiB [Default] is kept. With less than a twentieth free [Default], no new mission starts. When a write finds no space, the file is released and serves only for outcomes, stops, the brake, removals, expiry and their records. It is made again when there is space. `check --connections` says what takes the most space, by kind of stream.
- **STO-1.11.** **The catalog of a person.** The stream `catalog/<p>-<yyyymm>` names each conversation, mission, proposal, mandate, watch and decision that began in that month, with its kind and identifier, and nothing else; its state is read in its own stream. A stream is named there before its first event is written; one that was named and never born is ignored after 60 seconds. Lists of a person are answered from their catalog, newest first, never by listing the storage. It can be built again from the streams, and is deleted with the last thing it names.
- **STO-1.12.** **How a replica learns what the others do.** Each one writes `feed/<replica>-<day>`: which work is open (missions that wait, run or have ended, approved acts, watches with their next instant), sessions ended and the brake. **Work is announced before its first event is written, and an approval before it is recorded;** what was announced and never born, whoever takes over settles (below). At the start of a day it announces again what is still open, and only then closes the feed of the day before. It keeps the mark `alive-<replica>`, renewed every 10 seconds. Every replica looks for new feeds every 10 seconds, and reads the next number of each living one every 2. Whoever reads an announcement reads the stream itself: the feed is never the truth. A replica that could not complete a round for 10 seconds answers 503 in `/readyz`. On ending, a replica closes its feed. One that is not closed and shows no life gives its open work to the others (RUN-2.1), also after a restore; a feed is deleted 24 hours after it was closed or taken over. With a directory there is only one, and it is read at the start. **Whoever takes over a feed** takes all that this replica did not close. It first announces its open work in its own; then writes in each stream the event `taken`, with `from`, that replica, and `by`, itself, which is the owner from then on (RUN-2.1); and last writes `taken_over` as the next event of the old feed: it is the only event that another replica writes there. **`taken` is written also where nothing was born:** as event 1 of a mission, or as the next one of a proposal whose approval was not recorded. As each number is created once, either it was born or it was taken, never both. A mission that has only `taken` counts as not born: no list shows it. If it was of a watch, a mandate or a round, whoever took it begins it at once, as its event 2. If a person or a program had asked for it, asking again with the same key begins it, and after 24 hours it is deleted. A new watch or mandate that was announced and not born is asked for again by its person. Whoever finds its own feed taken over, or a `taken` with its name in `from`, answers 503, stops, and begins again with another identifier. The brake reads every feed to its end before it is shown as in force. `models/replicas.py` explores every order.
- **STO-1.13.** **Work of one replica at a time** (expiry, checking, sealing, packing, building a catalog again) is taken by creating the next event of `work/<name>-<day>`. If two do it at once, the result is the same.

## STO-2 What is kept

| Stream | Content | Kept [Default] |
|---|---|---|
| `person/<p>` | Preferences; a free text goes in a blob, so that it can be forgotten (PRV-4.5) | Until removed |
| `grant/<h>-<k>` | The grants of a person for one client, module and mandate or proposal, one after another (IDN-3.7) | A day after it continues in the next one; the last, until the person is removed, or as its mandate or proposal |
| `catalog/<p>-<yyyymm>` | What of a person began in that month (STO-1.11) | As the last thing it names |
| `feed/<replica>-<day>`; `work/<name>-<day>` | Open work of each replica; work of one at a time (STO-1.12, STO-1.13) | 24 hours after it is closed; 2 days |
| `conversation/<c>` | Messages and references to missions | 180 days after the last use |
| `incidents/<yyyymm>` | Summary of the incidents of Mergus (NTE-2.2), without rows or names of persons | 13 months |
| `notices/<p>-<yyyymm>` | Notices, advice, what was held back, weekly summary, and what was answered; each text in a blob | 400 days |
| `mission/<m>` | Events, plan revisions, labels, evidence references | As its conversation; those of a watch, mandate or round, 30 days |
| `proposal/<x>` | The change, rehearsal, decision and outcome | 400 days |
| `mandate/<d>` | Terms, uses, end | 400 days after its end |
| `watch/<w>` | Condition, checks, findings | 400 days after its end |
| `decision/<e>` | Choice, reason, prediction, outcome | Until its owner removes it |
| `craft/<k>` | Versions, tests, approvals | Until withdrawn |
| `vocabulary` | Approved words of the company, each text in a blob | Until changed |
| `seals` | The seals of all the chains (FMT-4.3) | Always |
| `audit/<replica>` | The audit chain | 400 days; what expires leaves its checkpoint (FMT-4.4) |
| `authority` | Who may do what (FMT-4.6), with accounts joined and separated | Always |
| `removals/<yyyymm>` | Contents removed (FMT-4.10) | Until `retention.backups` has passed since its month ended |
| `uses/<h>` | Uses of the mandates over one target (MND-1.8) | 400 days after the last of them ends |
| `sessions/<day>` | Sessions, by the hash of each one (IDN-2.7) | 2 days |
| `usage/<day>-<replica>` | Consumption by person and role | 400 days |
| `allowance/<day>`, `allowance/<day>-<p>`; `allowance/<yyyymm>` | Slices of the limits of the day and of the month (LIM-2.6) | 2 days; 2 months |
| `models` | Exams. Which model has each role is signed policy, in `authority` | Always |
| `egress/<day>-<replica>` | What left, to whom and of which class | 400 days |
| `signals/<p>-<yyyymm>` | What each person saw, closed or turned off, and why | 400 days |
| `signals/things-<yyyymm>` | Switches of authors and administrators; what was answered for a thing (NTE-2.4) | Until changed; answers, 90 days |
| `quality/<day>-<replica>` | Totals by kind of signal, notice and answer | 400 days |

- **STO-2.1.** Values obtained from a module are kept in evidence blobs for 30 days [Default], so that a conversation can be reread. Afterwards only the receipt, the question and the hash remain, and the answer offers "ask again".
- **STO-2.2.** A result larger than 1 MiB [Default] is never kept: its receipt is, and it is asked again when needed.
- **STO-2.3.** Prompts and raw model outputs are not kept, only their hashes and sizes, unless an administrator turns on a diagnostic record for a stated person who accepts it, for at most 7 days.
- **STO-2.4.** **What expires is divided by time.** A stream that does not end by itself and whose events expire is divided by month or day in its name, and is deleted whole. What is still in force when a month ends (what is turned off, what was closed and does not return) is written again at the start of the next one.

## STO-3 Encryption

- **STO-3.1.** Every blob and event with content of a person is encrypted with AES-256-GCM under a data key of that person. The data key is stored wrapped by the installation key, a secret file.
- **STO-3.2.** Nonces are 96 random bits. The key of a person and that of the company are replaced by a new one every year; old ones still read. To reach 2^32 uses, where random nonces stop being safe, one key would need 136 writes a second during the whole year, which the limits of LIM do not allow.
- **STO-3.3.** The associated data of each encryption names the stream and the number of an event, the key of a blob, and the path of a key (FMT-5.2). An event or a key moved to another place does not open. A blob is checked against its name before it is opened, and is not used if it differs.
- **STO-3.4.** Rotating the installation key wraps every data key again and rewrites no content.
- **STO-3.5.** Removing a person destroys its data keys: its content becomes unreadable at once, while chains of hashes stay valid. Backups that have not expired can still open it (STO-4.4).
- **STO-3.6.** **What belongs to the company** is encrypted with a key of the company, not of the person: from its approval, the exact calls, the impact and the outcome of each change; shared decisions; approved words and crafts. The person is told so before approving or sharing.
- **STO-3.7.** Each conversation, and each grant of a proposal or a mandate, has its own key, wrapped by that of the person. Deleting or ending it destroys that key at once, although the encrypted bytes take a day to go.

## STO-4 Backup, restore, upgrade

- **STO-4.1.** `nucifraga backup` writes a consistent copy with the service running or stopped, without talking to it, as C6 asks (DLV-10.8 of `ornis`; the sheet says `both`), and without the network, except for its own storage if it is an object store. It copies in this order: `seals`, then `authority`, `removals`, proposals, mandates and audit up to what the last seal names or further, then the rest, and at the end every blob and then every key that exists. A stream is copied by following its numbers (after a batch comes the one named by its last number plus one, until there is none), never by a list of its folder. In a kind that is packed (FMT-3.8), when the next batch is missing it looks for the pack, and if there is one it copies it in place of the batches. As nothing written changes, what was added meanwhile only makes the copy longer than its seal. What expired meanwhile is left out and said. The copy has the layout of FMT-3.1, with an index of names and hashes. The wrapped keys go in it; the installation key does not. `<destination>` is an empty folder, or one that it makes; otherwise `NUC_STO_NOT_EMPTY`. `backup.json` is written last: a copy without it is no backup. In a directory, `backup` holds the file `copying` with a shared lock of the system; `restore` and `keys change` need it exclusive, or end with `NUC_STO_LOCKED`.
- **STO-4.2.** `nucifraga verify-backup` checks every hash, number and chain, opens no connection and writes only temporary files. `backup.json` is canonical, and beside it `backup.sha256` holds its SHA-256 in 64 digits and a line feed: that finds damage, not whoever changes both on purpose. It also checks that `installation` is that of its file, that `format` and `installation` are listed, that no path is given twice, not even with another letter case, and that each blob is named by its hash. The report gives the first 999 findings and one more that says how many are left.
- **STO-4.3.** After a restore, Nucifraga starts in `read_only`, and the grants of persons are asked again. An administrator signs, on the page `/administration/restore` of the own address, that it may leave `read_only`, seeing what policy and removals came from outside and are not in the backup, and the note of `ornis` if there is one. It can be signed only when the last `authority` was read from outside, or when there never was an outside place; otherwise STO-4.4 applies. In a version where nobody can sign in yet, it does not wait. After a restore, and after what STO-4.8 says, every session has ended and every link and code of a single use is void.
- **STO-4.4.** **After a restore, what was removed stays removed.** If there is an outside copy, it takes the last `authority` and `removals` from it (FMT-4.6, FMT-4.10): removed persons, deleted conversations, withdrawn passkeys and ended acceptances do not return. If one is configured, or ever was (FMT-4.6), and its `authority` cannot be had, it does not open to persons: only an accepted administrator of the backup enters, with a fresh sign-in, to `/administration/restore`, and `/readyz` answers 200. There they can open it to **only reading** at once, by signing that they read that persons removed or cut since the backup may have access again; they can also open it only to administrators; it is recorded, told to all administrators and shown until the outside place answers. **Everything else that is signed stays closed** until it answers (FMT-4.8) or by APR-4.18: approving, mandates, passkeys, accepting and withdrawing administrators, policy, programs, connections, configuration, leaving `read_only`, and removing persons, except by the command of IDN-4.6. It is so because that administrator could be one who was withdrawn later. The grant to look (IDN-3.1) can be given again, and with it one reads. If there never was an outside place, `authority` is that of the backup: an administrator who is in it signs that they accept it, seeing its date and that what was removed later may have returned, and that warning stays. That sheet asks whom to remove or cut again.
- **STO-4.5.** Every event names its schema version. A release reads the events of its own and of every earlier version, because much is kept for years. The formats of `authority`, `seals` and `audit` do not change in all of version 1, so that the previous version can also read them after returning to it. Old events are never rewritten: they are converted when read.
- **STO-4.6.** The previous version does not read new state: `downgrade` is `restore_only`.
- **STO-4.7.** **A restore is not a cut.** It writes a signed record that names the last outside seal and the interval that is missing, and `audit verify` always shows it. A chain that is behind the outside seals without that record is reported as cut.
- **STO-4.8.** **An upgrade undone by `ornis`** (UPG-1.21 of `ornis`) puts back the state of before without a restore, so Nucifraga finds itself behind its outside seals. It does not guess: it starts in `read_only`, shows the interval, and an administrator signs it as a restore. The note that `ornis` writes in the outside place (DLV-10.10 of `ornis`) is shown beside it, but it does not replace the signature, because whoever wrote it could be hiding a cut.
- **STO-4.9.** **A restore never repeats an effect.** After it, every open approval is void, also one that waited for the second person; every mandate is paused; and every `change` with an intent and no outcome is resolved by RUN-3.3 and RUN-3.4.
- **STO-4.10.** **How it is restored on disk.** `nucifraga restore <source>` works with the service stopped, and first checks the backup as STO-4.2, and that `storage.key` opens its keys; otherwise `NUC_STO_KEY`, with nothing touched: the key of that time is put in `storage.key`, it is restored, and then the key is changed. It takes `lock`. If a restore with `complete` was left half done, it ends that one first. It deletes `replaced/`, copies the backup to `restoring/` with its index, flushes every file and folder, and only then writes and flushes `restoring/complete`. Then, by whole entries of the first level: (1) it moves every entry of the storage to `replaced/`, except `lock`, `copying`, `reserve`, `socket`, `restoring/` and `replaced/`; (2) it moves every entry of `restoring/` to its place, except `backup.json`, `backup.sha256` and `complete`; (3) it deletes `complete` first and then `restoring/`. Each folder is flushed after each step.
- **STO-4.11.** **A restore that was cut** is ended by the next start or by the same command, before looking at `format`. The step is known by the index: while every first-level name of `backup.json` is still in `restoring/`, it is in (1); if one is missing, in (2). `restoring/` without `complete` is deleted, and the state of before is untouched. `replaced/` is deleted when `/readyz` first answers 200. `models/restore_cut.py` cuts it after every step. `--to <directory>` writes in another empty directory and touches nothing else. In an object store it restores only into an empty prefix, `NUC_STO_NOT_EMPTY`.
- **STO-4.12.** **A copy is not made of what is damaged without saying so.** `backup` checks each blob by its name and each chain while it copies. If one fails, it ends with code 5, names it, and does not write `backup.json` unless `--with-damage` is given, which the index states.
- **STO-4.13.** **Damage stays where it is.** A damaged stream, blob or key of a person closes only that item: it is shown as damaged, and all the rest works. Damage in `authority`, `removals`, `seals`, `audit`, `uses`, a proposal or a mandate follows RUN-6.3. Once a week everything kept is read and checked, slowly, and what is found is told.

## Codes

`NUC_STO_NOT_CONDITIONAL`, `NUC_STO_LOCKED`, `NUC_STO_DAMAGED`, `NUC_STO_REMOVALS_MISSING`, `NUC_STO_NOT_EMPTY`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | The same scenario on a directory and on an object store | The same events, byte for byte except nonces and what depends on them: encrypted texts and their hashes | STO-1.1 |
| 2 | Power cut simulated between each write and flush | Every stream opens; the last event is whole or absent | STO-1.4 |
| 3 | Two writers create event 8 | One succeeds, the other reads and decides again | STO-1.2 |
| 4 | Delete every index | Rebuilt; the same lists | STO-1.5 |
| 5 | Remove a person, then read its blobs with full access to storage | Unreadable; the audit chain verifies | STO-3.5 |
| 6 | Restore a backup taken with an approval open | The approval is void, nothing executes | STO-4.9 |
| 7 | The process is killed after each single step of a restore, and started again | The state of before, or that of the backup, whole; never a mixture | STO-4.11 |
| 8 | Restore with the outside copy unreachable; an administrator opens it | Persons read; every approval answers that it is closed, and why | STO-4.4 |
| 9 | An administrator withdrawn after the backup tries to approve then | Refused | STO-4.4 |
