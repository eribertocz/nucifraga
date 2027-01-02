# Operation

## Purpose

State what whoever operates Nucifraga can see, expect and recover, without reading its code.

**Depends on:** `../delivery.md`, `../architecture/storage.md`, `../behavior/administration.md`.

## OPS-1 Commands

- **OPS-1.1.** Exit codes, the same for all commands:

| Code | Meaning |
|---|---|
| 0 | Done, or healthy |
| 1 | It could not be done; the reason is on the screen |
| 2 | The command was written wrongly |
| 3 | The configuration or a secret is wrong |
| 4 | Storage is not available, is locked or is of a newer version |
| 5 | A verification found an alteration or a difference |
| 6 | Something it needs did not answer |

The code decides it: `NUC_DEL_COMMAND` and `NUC_DEL_COMMAND_LATER`, 2; `NUC_DEL_CONFIGURATION`, `NUC_STO_KEY` and
`NUC_IDN_LOCAL_ONLY`, 3, and so `NUC_STO_NOT_CONDITIONAL`; `NUC_STO_LOCKED`, `NUC_STO_UNAVAILABLE`, `NUC_AUD_CANNOT_RECORD` and `NUC_DEL_STATE_NEWER`, 4; `NUC_STO_DAMAGED`, `NUC_AUD_BROKEN`
and a verification that finds something, 5; something outside that does not answer, 6, as `NUC_AUD_NO_OUTSIDE_COPY`, and as `NUC_DEL_NOT_ANSWERING` in `check --connections`; any other, 1.

- **OPS-1.2.** `probe` asks for `/readyz` and answers 0 if it is 200, or 1, within 5 seconds, also if a disk does not answer: it does not touch the storage. `version` reads no configuration. `probe` connects to `listen_address`, or to the computer itself if it is `0.0.0.0` or `::`, with the name of `server.address`. It accepts whatever certificate is presented there, because it sends nothing and believes only the status and that the answer carries `X-Request-Id`, so that another program in its port is not taken for Nucifraga: it is the only exception to THR-4.2. A configuration that cannot be read gives 1. When nobody answers, or it is not 200, its code is `NUC_DEL_NOT_ANSWERING`, with a text for each case.
- **OPS-1.3.** Every command has `--json`: it writes to the standard output one `nucifraga.report`, with the command, the code of exit and its findings, each with code, class, the key or path it speaks of, what happened and what to do. What is no fault, and the sentences of the end, go in its `notes`. `command` is the one of the list that was written, or `unknown`; that of the separate program is `nucifraga-verify`. `about` is the key for `NUC_DEL_CONFIGURATION`, or `line <n>`; `server.listen_port` for `NUC_DEL_LISTEN`; `server.address` for `NUC_DEL_NOT_ANSWERING`; `storage.key` for `NUC_STO_KEY`, or the path of the key in use of the company when only that one does not open; the path for `NUC_STO_DAMAGED`, and for `NUC_AUD_BROKEN` that of FMT-4.11; the path that the person gave, for `NUC_STO_NOT_EMPTY` and what is of an argument; the path inside the storage of what could not be read, for `NUC_STO_UNAVAILABLE` in `backup` and on verifying the record; `storage.path` for the other codes of storage; and empty for the rest. It is cut as TXT-1.5 says. Without it, the same in sentences. `serve` has no report, with `--json` or without: it writes only log lines, in the standard output, and the last one of a failed start has its code. **The orders of `ornis`** (DEL-4.1, DEL-4.9) are the exception: with `--json` or without, the standard output has only what DEL-4.9 says, and the rest goes to the standard error as log lines.
- **OPS-1.4.** **`check --connections`** does what `check` does and, if that passes, tries each thing that is configured, each one within 10 seconds, also if one fails; it writes nothing in any place. **Storage,** with the service running or stopped, and without its lock: that the disk serves, that `storage.key` opens it, the size by kind of stream, the greatest first, and what the last check of each week found and is still damaged. **Outside copy:** that it answers, that its `installation` is that of this storage or it is empty, and how old its last seal is. Whether an object store keeps the condition of FMT-4.9 can only be tried by writing, so it says that the start tries it. **Measures:** that the place accepts an empty sending; one that answers and refuses it is `NUC_DEL_CONFIGURATION`. What does not answer is code 6, and what is wrong has its own; if there are several, the exit is the first of 3, 4, 5 and 6 that there is. A storage that was never begun is a note.

## OPS-2 What it measures

- **OPS-2.1.** Names begin with `nucifraga_`. No label holds a person, a name of the company, a text or an identifier that grows without limit.

| Measure | For |
|---|---|
| Missions by kind and end; time to begin and to answer | Is it serving? |
| Queue and its wait, by lane | Is there enough capacity? |
| Calls, errors and time, by module and by model provider | Who is failing? |
| Tokens and money against the allowance | How much does it cost? |
| Proposals by state; age of the oldest `unknown` | Does something await a person? |
| Age of the last seal and of its outside copy; time of each one | Is the record safe? |
| Refusals by code; quarantines | Is someone trying something? |
| Size, slowness and objects of storage, by kind of stream | Will it last? |
| Writes refused because another won, by kind of stream; takeovers | Are the replicas in each other's way? |
| Delay of the last round of feeds (after 1.0) | Does each one know what the others do? |
| Places used, by lane; rounds joined or stopped | Who gives way? |
| Time from a change to its seal outside | Is the record slowing the work? |

- **OPS-2.6.** **The names,** a closed list that each version makes longer. Those of 0.2, all without an identifier in their labels; `kind` is one of STO-2 and `code` one of `codes.md`:

| Name | Kind | Labels |
|---|---|---|
| `nucifraga_seal_age_seconds`, `nucifraga_outside_copy_age_seconds` | Value | — |
| `nucifraga_seal_seconds`, `nucifraga_outside_copy_seconds` | Histogram | — |
| `nucifraga_record_to_outside_seconds`: from the first record that a seal covers until that seal is outside | Histogram | — |
| `nucifraga_storage_bytes`, `nucifraga_storage_objects`: as the last `expire` of each day counted them | Value | `kind` |
| `nucifraga_storage_write_seconds` | Histogram | `kind` |
| `nucifraga_storage_free_bytes` | Value | — |
| `nucifraga_refusals_total`, `nucifraga_alerts_total` | Counter | `code` |

- **OPS-2.2.** It alerts the administrator, inside Nucifraga, and by the lasting notices of Ceyx when they exist (OPEN-4 of `ornis`): record that does not verify; outside copy late 15 minutes; a change in `unknown`; storage not writable or with less than a tenth free; a module or every model down 5 minutes; a certificate or secret that it could not read again; 80 % of the allowance; 3 quarantines in an hour [Default].
- **OPS-2.3.** A log line has `timestamp`, `level`, `code`, `message`, `request_id`, `trace_id`, `mission` and `replica`. It never has texts of a person or of data. `timestamp`, `level`, `message` and `replica` are always there; the others, only when they exist. **Writing the log never stops the service**, nor its end: whoever reads it may be slow or not read. 1,000 lines wait at most [Default]; those that do not fit are lost, and when it is read again a line says how many.
- **OPS-2.4.** **An alert also leaves the screen.** Each alert of OPS-2.2, and each new passkey, acceptance or `--replace` that waits, is also: a log line with its own code and level `error`, written although the storage is full; a measure, `nucifraga_alerts_total`, with its code; and a notice handed to `ornis` for its mail (REQ-5.28). It says the kind, the instant and the address of Nucifraga, never a name, a figure or a text. While no way out of the screen is configured, `check` and the administration say so.
- **OPS-2.5.** **What it aspires to:** to answer 99.9 % of the minutes of a month with one replica well kept, without counting the announced stops [Target]; and to lose nothing confirmed, except what a lost disk had after the last backup (OPS-3.1). The guide recommends a backup each day.

## OPS-3 Recovering

- **OPS-3.1.** What can be lost is what happened after the last backup. RUN-3.3 finds the changes whose intent is in the backup. Later ones are only in the record of each module: the restore names that interval (STO-4.7) and says where to look.
- **OPS-3.2.** To be working again after a restore of 10 GB in 1,000,000 objects: 60 minutes, on the disk of PRF-1.8 [Target]. That is what the reference load leaves in 400 days, by this count: 360,000 missions, 60,000 closed conversations, 120,000 batches of the open ones, 100,000 of the last month of `audit` and `seals`, 200,000 blobs of evidence, and what is left for keys and the rest. Each release restores a real backup of the previous one and measures it.
- **OPS-3.3.** The administrator can rehearse a restore apart, with `restore --to <empty place>`, which touches nothing alive. What is restored apart is started only with another `audit.outside_copy`, or without one.
- **OPS-3.4.** The guide has the steps for: disk full, key lost, storage damaged, provider or address changed (APR-4.17), brake that cannot be released and only administrator gone (APR-4.18), record damaged (RUN-6.3). Losing the installation key loses the content; that of the record can still be verified.

## OPS-4 Size

- **OPS-4.1.** The reference load is 200 persons, 50 with a mission at once, 2,000 questions a day and 100 dashboards opened a minute. The release publishes what it consumed with it: memory, storage by day, requests to the object store and tokens [Target].
- **OPS-4.2.** What an object store is asked for is bounded: events without effect are grouped (STO-1.6), and an idle replica makes at most 60 requests a minute for each living replica [Target].

## OPS-5 What it needs from its neighbors

- **OPS-5.1.** `reference/consumed.md` says, for each version, the exact version of each module with which it was tested, the contracts it reads and from which rule. It is generated from the registry, and the CI compares it with the board of dependencies of `ornis`, which is read at the start of each session of specification (DEP-3.3).

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Search the names of 1,000 invented persons and metrics in logs and measures after a day of use | None | OPS-2.1, OPS-2.3 |
| 2 | The disk is filled during a mission | It stops without damage; the alert arrives; with space, it goes on | OPS-2.2, OPS-3.4 |
| 3 | Restore apart while the service runs | The service does not notice | OPS-3.3 |
