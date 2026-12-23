# Configuration

## Purpose

State every key that the administrator writes before the start. What is governed while running is in ADM.

**Depends on:** `../delivery.md`.

## CFG-1 Rules

- **CFG-1.1.** One TOML file. An unknown key is an error that suggests the nearest one. A secret is never a value: it is `{ file = "<path>" }`, as C6 asks (DLV-6.4).
- **CFG-1.2.** Each key says its default and limits. All need a restart except certificates, authorities and secrets, which are read again. This table is generated from the code, and the CI compares it.
- **CFG-1.3.** With only the required ones, everything is safe: nothing leaves and nothing changes without asking.
- **CFG-1.4.** Here is only what must be known before starting. What an administrator signs while running (which classes a model may receive, its role, levels, allowances of persons and roles, mandates, programs) is policy (ADM-1.1) and has no key here, so that whoever edits a file cannot lower a protection. Of what is here, ADM-1.1 only shows it: the limit of the installation, prices, the MCP door and the outside copy. If a file raises that limit, opens that door or removes that copy, it starts in `read_only` until an administrator signs the difference.

## CFG-2 Keys

| Key | Default | Meaning |
|---|---|---|
| `server.address` | required | Public address |
| `server.previous_address` | none | The one before, for 30 days (APR-4.17) |
| `server.listen_address`, `server.listen_port` | `127.0.0.1`, `47403` | Where it listens |
| `server.tls_certificate`, `server.tls_key`, `server.tls_reload` | none | Own certificate and how it is read again |
| `server.tls_trust_bundle` | none | Additional authorities |
| `storage.path` or `storage.s3` | one required | Absolute path of a directory; or bucket, region, address and credentials |
| `cache.path` | none | Local copies, which can be lost |
| `storage.key` | required | Installation key; `ornis` generates it |
| `audit.signing_key` | required | Signs the seals; generated, and kept apart from the storage |
| `language` | that of the browser | Language when it is not known |
| `identity.mode` | `provider` | `provider` or `local` (IDN-5) |
| `identity.issuers[]` | required in `provider` | `id`, `issuer`, client, secret, claim of groups, greatest scopes, and way of acting for a person (`auto` by default: it uses the first of IDN-3.2 that works) (C6, DLV-12.2). Several are accepted |
| `identity.role_mapping` | none: nobody enters | Which roles each group gives: reader, author, administrator, auditor. A group may give two, such as administrator and auditor (ACS-1.9 of `ornis`) |
| `modules.accipiter`, `.ceyx`, `.mergus`, `.ornis` | none | Address of each one; at least one |
| `modules.menura_project` | none | Where the definitions are kept |
| `models[]` | none | Name, address, format, key file, inside or outside, and price if any |
| `mcp.enabled` | `false` | Opens the door for agents |
| `sessions.idle`, `sessions.longest` | `30m`, `12h` | From 5 minutes to 8 hours; from 1 to 24 hours |
| `retention.conversations`, `retention.evidence` | `180d`, `30d` | From 30 to 1,095 days; from 1 to 400 |
| `retention.record` | `400d` | Audit, proposals, usage and what left. From 90 to 3,650 days |
| `retention.backups` | `400d` | Age of the oldest backup that is kept, for the removals of `authority` |
| `notices.per_day` | `3` | From 0 to 10 |
| `limits.tokens_per_day` | required if there is a model | Of the whole installation |
| `limits.missions_per_person`, `limits.missions_per_replica` | `3`, `50` | From 1 to 20; from 1 to 500 |
| `audit.outside_copy` | none, with a permanent notice | Where the seals are copied |
| `telemetry.otlp_endpoint` | none | Where measures are sent |
| `limits.kinds.*` | those of LIM-1.1 | Between a tenth and ten times |

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | `storge.path` | Error that suggests `storage.path` | CFG-1.1 |
| 2 | Only the required keys | `check` passes; nothing leaves | CFG-1.3 |
