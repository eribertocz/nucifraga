# Configuration

## Purpose

State every key that the administrator writes before the start. What is governed while running is in ADM.

**Depends on:** `../delivery.md`.

## CFG-1 Rules

- **CFG-1.1.** One TOML file. An unknown key is an error that suggests the nearest one. From 0.2, every error of this file says the file, the line and what to write (DEL-6.1). A secret is never a value: it is `{ file = "<path>" }`, as C6 asks (DLV-6.4). `server.tls_key` is a path in text, as the certificate (DLV-6.7), and its file is as private as the others. Every path is complete: a relative one would depend on the folder from which each command is run, and is an error.
- **CFG-1.2.** Each key says its default and limits; what it admits, in words, and the version from which it has effect are in TXT-4. All need a restart except the certificate, its key, the authorities and the secrets of issuers, modules and models: they are read again on `SIGHUP`, and every 60 seconds if the file changed, so on Windows too. If the new one is wrong, the old one goes on and the log says it. `storage.key` and `audit.signing_key` are read only at the start. This table is generated from the code, and the CI compares it. Every version accepts the whole file and checks its form; `check` lists the keys that have no effect yet in that version. Of `time_zone`, whether that zone exists is looked at from the version in which it has effect; before, only its form. The file, and each one that it names, has at most 1 MiB: a larger one counts as one that cannot be read.
- **CFG-1.3.** With only the required ones, everything is safe: nothing leaves and nothing changes without asking.
- **CFG-1.4.** Here is only what must be known before starting. What an administrator signs while running (which classes a model may receive, its role, levels, allowances of persons and roles, mandates, programs, and models connected on the screen) is policy (ADM-1.1) and has no key here, so that whoever edits a file cannot lower a protection. Of what is here, ADM-1.1 only shows it: the limit of the installation, the MCP door and the outside copy. The last configuration accepted is in `authority` (FMT-4.6). If a file changes the outside copy, the issuers, the groups or a signing key, raises that limit, opens that door, adds a model from outside or shortens what is kept, it starts in `read_only` until an administrator signs the difference. What `ornis` changes goes the same way. The first configuration is accepted with `enroll`.
- **CFG-1.5.** **Where an error of the file is.** The line is that in which the key is written, counting from 1; for what is wrong inside a value of several lines, that of the part. For a key that is missing, the line of the header of its table (of that element, in a list of tables), or 1 if the table is not there or is the first level; if the table is there without a header of its own (`server.listen_port = 1`, or only `[storage.key]`), the line that first names it. When two do not agree, that of the first one named. A file that cannot be read has no line. `about` in a report goes on being the key.

## CFG-2 Keys

| Key | Default | Meaning |
|---|---|---|
| `server.address` | required | Public address. In the mode `local` it is `http://nucifraga.localhost` with its port (IDN-5.8), from 0.11 |
| `server.previous_address` | none | The one before, for 30 days (APR-4.17) |
| `server.listen_address`, `server.listen_port` | `127.0.0.1`, `47403` | Where it listens |
| `server.tls_certificate`, `server.tls_key` | none | Own certificate and its key; both or neither (DEL-4.3) |
| `server.tls_trust_bundle` | none | Authorities besides those of the system (THR-4.2). In the image, the only ones |
| `storage.path` | required | Absolute path of a directory |
| `storage.key` | required | Installation key; `ornis` or `nucifraga keys new` makes it (FMT-5.5) |
| `audit.signing_key` | required | Signs the seals; generated, and kept apart from the storage |
| `audit.previous_signing_key` | none | The one before, only to sign the change (FMT-4.5); it is removed afterwards |
| `language` | that of the browser | Language when it is not known |
| `time_zone` | `UTC`, with a note of `check` | The zone in which a day and a week are counted for limits, notices, mandates and hours shown. A week begins on Monday. That of a question is always the one of Accipiter; if the two differ, `check --connections` says so. A change counts from the next day, so that no limit is given twice |
| `limits.money_per_month` | none | Maximum for the month (LIM-2.5): `{ currency = "EUR", amount = "200" }` |
| `identity.mode` | `provider` | `provider` or `local` (IDN-5) |
| `identity.issuers[]` | required in `provider` | Several are accepted (C6, DLV-12.2), each with its own `id`. Required in each: `id`, `issuer`, `client_id`, `client_secret`. By default, `groups_claim` is `groups`; `scopes`, the greatest ones, `["openid"]`; and `acting`, the way of acting for a person, `auto`: the first of IDN-3.2 that works. Optional, each with its secret: the clients to change, to prepare, of mandates and of the machine (IDN-3.4, IDN-3.6, IDN-3.8); without one, what needs it is not available |
| `identity.role_mapping` | none: nobody enters | Which role each group gives, one name: `reader`, `author`, `administrator`, `auditor`, `reader-auditor`, `author-auditor` or `administrator-auditor`. Whoever is in several has all their roles. An administrator can do also what an author does, and an author what a reader does |
| `modules.accipiter`, `.ceyx`, `.mergus`, `.ornis` | none | Address of each one. Without any, `check` says it as a note |
| `modules.menura_project` | none | Where the definitions are kept |
| `models[]` | none; they can also be connected on the screen (ADM-1.6) | Name, its own; address, which is `https` if it is outside; format, key file, inside or outside, and price if any |
| `network.proxy` | none | Proxy for what goes outside: models, object store, measures. An `https` address without user or password. Also for a provider of the company that is outside. An address of the computer itself, or written as an IP of a private network, never goes through it. Never for the other modules, the provider that `ornis` includes or the computer itself |
| `mcp.enabled` | `false` | Opens the door for agents |
| `sessions.idle`, `sessions.longest` | `30m`, `12h` | From 5 minutes to 8 hours; from 1 to 24 hours. The first is not longer than the second |
| `retention.conversations`, `retention.evidence` | `180d`, `30d` | From 30 to 1,095 days; from 1 to 400 |
| `retention.record` | `400d` | Audit, proposals, usage and what left. From 90 to 3,650 days |
| `retention.backups` | `400d` | Age of the oldest backup that is kept (FMT-3.5). From 1 to 3,650 days |
| `notices.per_day` | `3` | From 0 to 10 |
| `limits.tokens_per_day` | required if there is a model; if none is in the file, it is asked with the first one that is connected on the screen (ADM-1.6) | Of the whole installation |
| `limits.missions_per_person`, `limits.missions_per_replica` | `3`, `50` | From 1 to 20; from 1 to 500 |
| `audit.outside_copy` | none, with a permanent notice | Directory or object store for the seals (FMT-4.5). Of the object store, `bucket`, `region`, `access_key_id` and `secret_access_key` are required; without `prefix` it begins at the root, and without `endpoint` it is that of the region. `endpoint` is an `https` address, or `http` on the computer itself. `path` is the complete path of a folder that exists |
| `telemetry.otlp_endpoint` | none | Where measures are sent, by OTLP over HTTP with Protobuf, each minute; `/v1/metrics` is added to it |
| `limits.kinds` | those of LIM-1.1 | For each kind of mission, `time`, `tokens` and `calls`, each one optional: between a tenth, rounded up, and ten times. The kinds are `answer`, `project`, `guide`, `diagnose`, `investigate`, `build`, `operate`, `round`, `watch` and `routine`. Where LIM-1.1 gives two amounts, it changes the greater one: that of `round` with advice, of a `watch` that found something, and of a `routine` with `read` or `judge` |

## CFG-3 A complete file

- **CFG-3.1.** These are the exact names, also of what goes inside each table. A key that is not here or in CFG-2 is an error. A time is a whole number with `s`, `m`, `h` or `d`. In a message, a key inside a list says its place, counting from 1: `identity.issuers[2].client_id`.

```toml
language = "es"
time_zone = "Europe/Madrid"

[server]
address = "https://nucifraga.example.com"
listen_address = "127.0.0.1"
listen_port = 47403
tls_certificate = "/etc/nucifraga/tls.crt"
tls_key = "/etc/nucifraga/tls.key"     # a path, like the certificate: C6, DLV-6.7
tls_trust_bundle = "/etc/nucifraga/ca.pem"

[storage]
path = "/var/lib/nucifraga"
key = { file = "/etc/nucifraga/storage.key" }

[audit]
signing_key = { file = "/etc/nucifraga/audit.key" }
# previous_signing_key = { file = "" }   # only while the key changes
outside_copy = { path = "/mnt/outside/nucifraga" }   # or: { s3 = { bucket = "", prefix = "", region = "", endpoint = "", access_key_id = { file = "" }, secret_access_key = { file = "" } } }

[identity]
mode = "provider"
role_mapping = { "ornis-administrator" = "administrator", "ornis-author-auditor" = "author-auditor", "ornis-reader" = "reader" }

[[identity.issuers]]
id = "company"
issuer = "https://id.example.com"
client_id = "nucifraga-read"           # only looks
client_secret = { file = "/etc/nucifraga/oidc.secret" }
change_client_id = "nucifraga-change"  # the client that asks for the passkey each time (IDN-3.6)
change_client_secret = { file = "/etc/nucifraga/change.secret" }
prepare_client_id = "nucifraga-prepare"  # drafts, without a passkey for each one
prepare_client_secret = { file = "/etc/nucifraga/prepare.secret" }
mandate_client_id = "nucifraga-mandate"  # off until an administrator turns it on (IDN-3.8)
mandate_client_secret = { file = "/etc/nucifraga/mandate.secret" }
machine_client_id = "nucifraga-machine"
machine_client_secret = { file = "/etc/nucifraga/machine.secret" }
groups_claim = "groups"
scopes = ["openid", "offline_access"]
acting = "auto"                        # auto, exchange, resource

[modules]
accipiter = { address = "https://accipiter.example.com" }
ceyx = { address = "https://ceyx.example.com" }
mergus = { address = "https://mergus.example.com", token = { file = "/etc/nucifraga/mergus.token" } }
menura_project = "/srv/semantic"

[[models]]
name = "inside"
address = "http://127.0.0.1:8000"
format = "chat-completions"            # chat-completions, messages
key = { file = "/etc/nucifraga/model.key" }
outside = false
price = { currency = "EUR", input_per_million = "0", output_per_million = "0" }

[limits]
tokens_per_day = 5000000                # about 80 of the longest questions; most use far less
kinds = { investigate = { time = "20m", tokens = 1200000, calls = 160 } }
```

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | `storge.path` | Error that suggests `storage.path` | CFG-1.1 |
| 2 | Only the required keys | `check` passes; nothing leaves | CFG-1.3 |
