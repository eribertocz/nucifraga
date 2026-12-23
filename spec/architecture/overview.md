# Architecture

## Purpose

State the shape of Nucifraga, its components, the direction of dependencies and how it grows.

**Depends on:** `02-principles.md`, `runtime.md`, `storage.md`.

## The whole

```text
   Person in Ceyx        Program or agent        Administrator
         |                      |                      |
   +-----v------+        +------v------+        +------v------+
   |   pieces   |        |  API, MCP   |        |   command   |     doors
   +-----+------+        +------+------+        +------+------+
         +----------------------+----------------------+
                                |
   +----------------------------v-----------------------------+
   |  MISSION ENGINE   durable, resumable, one owner at a time |
   +---------+-------------------------------------+----------+
             |                                     |
   +---------v----------+   plan, never effects   +v---------------------+
   |  MIND (uses AI)    +------------------------->  KERNEL (no AI)      |
   |  understand        |                         |  type and flow check |
   |  plan              |   typed, labelled       |  envelope, levels    |
   |  investigate       <-------------------------+  approval, mandates  |
   |  challenge         |   results               |  calculation         |
   |  write             |                         |  evidence, verifier  |
   +---------+----------+                         +----------+-----------+
             |                                               |
   +---------v----------+                         +----------v-----------+
   |  model gateway     |                         |  connections         |
   |  egress rule       |                         |  Accipiter  Ceyx     |
   +---------+----------+                         |  Mergus     Ornis    |
             |                                    +----------+-----------+
      any qualified model                          published contracts
```

## ARC-1 Shape

- **ARC-1.1.** Nucifraga is one program, `nucifraga`, that serves its doors, runs missions and embeds its pieces. It needs one connected module at least, a model endpoint to think, and an identity provider except on a single computer (IDN-5). Business figures need Accipiter.
- **ARC-1.2.** It is a C6 `service`. It starts and answers `/readyz` with 200 without a model configured. What needs one answers `NUC_MOD_NONE`; precise questions (UND-1.5), confirmed ones (RUN-7.1), approvals, watches and signals work.
- **ARC-1.3.** No module depends on Nucifraga. Nucifraga depends on no private part of a module.
- **ARC-1.4.** Ceyx is optional: without it the doors still work and the pieces are served by the own host (PCE-5).
- **ARC-1.5.** Mind and kernel are separate crates. The kernel MUST NOT depend, directly or indirectly, on the mind, the model gateway or any connection. The build fails otherwise.
- **ARC-1.6.** **The permit.** The function of a connection that changes something requires a `Permit`: a value that only `nucifraga-authority` can build, from one approval or mandate, for one exact call, usable once and impossible to copy. A path that changes something without authority does not compile. A test proves it by trying to compile such paths.
- **ARC-1.7.** **Isolation of reading.** Whatever parses a file from outside runs in a helper process without network, secrets or storage, with limits of memory and time. Until documents are supported there is no such parser.

## ARC-2 Components

| Layer | Crate | Owns |
|---|---|---|
| 0 | `nucifraga-contracts` | Types generated from the schemas; canonical JSON |
| 1 | `nucifraga-ports` | Interfaces: clock, randomness, store, model, connection, identity, secrets, record, knowledge |
| 2 | `nucifraga-labels` | Labels and their lattice (FLW) |
| 2 | `nucifraga-calculation` | Exact and statistical operators (CAL) |
| 3 | `nucifraga-kernel` | Plan checking, envelope, levels, limits (PLA, CAP, LIM) |
| 3 | `nucifraga-authority` | Proposals, approvals, mandates (APR, MND) |
| 3 | `nucifraga-evidence` | Evidence, answers, verifier (EVD) |
| 4 | `nucifraga-mind` | Understanding, planning, investigation, writing (UND, INV, BLD) |
| 4 | `nucifraga-memory` | Decisions, vocabulary, crafts (MEM, CRF) |
| 4 | `nucifraga-watch` | Watches, advisor and signals (WCH, ADV, NTE) |
| 4 | `nucifraga-map` | Map and pages of things (MAP, THG) |
| 5 | `nucifraga-engine` | Missions, leases, scheduling (RUN) |
| 6 | `nucifraga-models` | Model adapters and the egress gate (MOD) |
| 6 | `nucifraga-accipiter`, `-ceyx`, `-mergus`, `-menura`, `-ornis` | One connection each (CNX); that of Menura is its library |
| 6 | `nucifraga-packs` | Knowledge by language (EXP-2) |
| 6 | `nucifraga-identity`, `-store`, `-audit` | Adapters of their ports |
| 7 | `nucifraga-api`, `-mcp`, `-pieces` | Doors: translate, never decide |
| 8 | `nucifraga` | Configuration, wiring and commands |

- **ARC-2.1.** A crate depends only on crates of a lower layer, and never on another of layer 6 or 7. `architecture/order.toml` holds the order and a test enforces it.
- **ARC-2.2.** Layers 0 to 3 perform no input or output, read no clock and generate no randomness.
- **ARC-2.3.** Each outside library is named by one crate only, behind a port or a narrow module. Except these, which `architecture/order.toml` lists with the crates that may name them: `serde`, `serde_json` and `zeroize`; `aws-lc-rs`, in `nucifraga-contracts` only for SHA-256, and in `-store`, `-identity` and `-audit`; `tokio` and `tracing`, only from layer 5 up.
- **ARC-2.4.** A new module, model provider or door is a new crate of layer 6 or 7 plus one line in the wiring. It changes no lower layer.
- **ARC-2.5.** The kernel is small on purpose: layers 2 and 3 together SHOULD stay under 12,000 lines without tests [Default], so that a person can review all that guarantees safety.

## ARC-3 Growing

- **ARC-3.1.** Every replica is equal and holds no state that only it knows. Any replica can continue any mission.
- **ARC-3.2.** With a local directory there is one replica. With an object store there are one or more. No other server is added to grow.
- **ARC-3.3.** Work is divided by mission: one owner at a time, taken over by an event of its stream (RUN-2).
- **ARC-3.4.** Three lanes, each with its own capacity: `interactive`, `background` (deep missions), `watch` (watches, routines and rounds). A full lane never delays another.
- **ARC-3.5.** One Nucifraga serves one environment of the platform: one Accipiter, at most one Ceyx, and the Mergus projects that feed it.

- **ARC-3.6.** **Conformance kit.** Every connection, model adapter and storage passes the same published suite for its port, with a simulated neighbor that fails in every way the port allows. Passing it is the condition to be added, whoever writes it.
- **ARC-3.7.** **Upgrade without stopping.** With several replicas, versions may be mixed during an upgrade: events are written in the older schema until every live replica announces the newer version. With one replica, the upgrade stops it for seconds and missions continue afterwards.

## ARC-4 Failing well

| Down | What happens |
|---|---|
| Every model | Watches, approvals, evidence and past answers work; new questions answer `NUC_MOD_UNAVAILABLE` |
| Accipiter | Missions that need data wait up to their time limit, then state it as an unknown; no old figure is shown as current |
| Ceyx | Every door except the hosted pieces works |
| Mergus | Diagnosis states that the operational state is not available |
| Identity provider | Open sessions last as IDN-2.7 says and show what is kept; calls to modules stop when their token expires; no change is executed |
| Storage | `/readyz` answers 503; no mission step runs, because it could not be recorded |

- **ARC-4.1.** A connection that fails 5 times in 30 seconds opens its circuit for 30 seconds [Default] and never consumes the capacity of the others.

## ARC-5 Proving it

- **ARC-5.1.** These invariants hold in every reachable state, with a hostile model:
  1. nothing of level `change` or `reserved` happens without a permit;
  2. an approved change happens at most once, wherever the module offers a guard;
  3. no value read for one person reaches another;
  4. no figure is shown without evidence;
  5. every plan ends within its limits.
- **ARC-5.2.** Each invariant has three independent checks: the type system or the build where it can express it; a property test or an exhaustive model; and an attack suite in which the model is replaced by an adversary.
- **ARC-5.3.** An invariant that cannot be checked is not promised.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Add a dependency from `nucifraga-kernel` to `nucifraga-models` | The build check fails naming both | ARC-1.5, ARC-2.1 |
| 2 | Start without a model configured | `/readyz` 200; a question answers `NUC_MOD_NONE` | ARC-1.2 |
| 3 | Stop one of two replicas during a mission | The other continues it; no step repeated with effect | ARC-3.1 |
| 4 | Fill the `watch` lane | A question starts within its normal time | ARC-3.4 |
| 5 | Stop storage during a mission | No further call to any module | ARC-4 |
