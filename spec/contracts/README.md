# Contracts

## Purpose

State the documents Nucifraga publishes and the rules they all follow.

**Depends on:** `../kernel/plan.md`, `../mind/evidence.md`, `../kernel/approval.md`.

## CON-1 Rules

- **CON-1.1.** JSON Schema 2020-12, closed: an unknown field is an error in what is received. Every document of Nucifraga carries `contract` and `contract_version`; `module.functions`, `person.proof` and `person.call`, which are not of this module, carry what their schema says.
- **CON-1.2.** Identity by SHA-256 of the canonical JSON, in the form of FMT-1 and FMT-2. Figures travel as decimal text; instants in UTC with their zone apart.
- **CON-1.3.** The types of the code are generated from the schemas. Each contract has valid examples, invalid examples with their expected error, and a kit so that others can test themselves. Beside each invalid example, `<name>.expected.json` says where and which word of the schema refuses it: `{"at": "<JSON Pointer>", "keyword": "<word>"}`.
- **CON-1.4.** Semantic versions by contract. A minor one only adds, and what was valid stays valid: to give a form to what an open object already admitted takes away; a major one takes the place of the previous one, after telling the projects that use it at least one version before; after 1.0, both live together until the next major version of the product (DEL-6).
- **CON-1.5.** Every text and list has a maximum in the schema.

## CON-2 The list

| Contract | What it is |
|---|---|
| `nucifraga.mission` | Goal, state, budget |
| `nucifraga.event` | A step of a mission |
| `nucifraga.plan` | Plan and its revisions |
| `nucifraga.capability` | An entry of the registry |
| `nucifraga.finding` | What a check found in a text that the AI wrote (EXP-6.2) |
| `nucifraga.answer` | Claims with evidence |
| `nucifraga.calculation` | Operator, inputs and result |
| `nucifraga.proposal` | An exact change |
| `nucifraga.authority` | Approval, signature and outcome |
| `nucifraga.mandate` | Bounded permission |
| `nucifraga.watch` | Condition and notices |
| `nucifraga.decision` | Decision, prediction and result |
| `nucifraga.craft` | Procedure |
| `nucifraga.policy` | What the administrator governs |
| `nucifraga.egress` | What was sent to a model |
| `nucifraga.audit_record`, `nucifraga.audit_start` | A record; the first one of a chain |
| `nucifraga.seal` | A seal (FMT-4.3) |
| `person.proof` | The signature, for the module that checks it (FMT-6) |
| `person.call` | One call of an envelope: module, method, path, conditions, hash of the body and end (FMT-6.2) |
| `nucifraga.envelope` | What a person signs (APR-4.15) |
| `nucifraga.stored_event`, `nucifraga.stream_start` | An event as it is stored (FMT-3.3); the start of a stream |
| `nucifraga.audit_checkpoint`, `nucifraga.outside_seal` | What remains of what expired; a file of the outside copy (FMT-4) |
| `nucifraga.restore`, `nucifraga.damage` | A restore, and an accepted damage (STO-4.7, RUN-6.3) |
| `nucifraga.heads`, `nucifraga.heads_index`, `nucifraga.configuration` | The heads that a seal names, and their index; the configuration accepted (FMT-4.3, FMT-4.6) |
| `nucifraga.keys` | The public keys that sign the seals (FMT-2.2) |
| `nucifraga.work` | What one replica does at a time (STO-1.13) |
| `nucifraga.backup` | The index of a backup (STO-4.1) |
| `nucifraga.error` | An error |
| `nucifraga.report` | What a command answers with `--json` (OPS-1.3) |
| `module.functions` | The functions that a module offers (CON-2.2) |
| `nucifraga.reading` | A precise question (UND-1.1) |
| `nucifraga.signal` | A signal and its note, for the host to draw (NTE-4.1) |
| `nucifraga.notice` | A notice or advice |
| `nucifraga.thing` | The page of a thing; its lines are those of the map |

- **CON-2.1.** The complete schemas, field by field, are written and approved with the version that uses them first, before its code, in `contracts/schemas/` with their examples. What must be the same for all of them is in `../architecture/formats.md`. This list is closed: another one is a change of the specification.
- **CON-2.2.** `module.functions` is not of this module: it is the form of the list of functions that every module publishes, proposed to `ornis` (REQ-5.2). Nucifraga publishes its own with it, and builds the parity ledger from those of the others.
