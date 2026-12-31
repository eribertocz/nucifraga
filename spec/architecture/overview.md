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
- **ARC-1.6.** **The permit.** The function of a connection that changes something requires a `Permit`: a value that only `nucifraga-authority` can build, from one approval or mandate, for one exact call, usable once and impossible to copy. A path that changes something without authority does not compile. A test proves it by trying to compile such paths. **Two interfaces are not in `nucifraga-ports`,** because their argument is a proof. That of changing is in `nucifraga-authority` and takes a `Permit`. That of asking a model is in `nucifraga-kernel` and takes a `Cleared` request, which only the gate of MOD-5.3 can build. The adapters implement them.
- **ARC-1.7.** **Isolation of reading.** Whatever parses a file from outside runs in a helper process without network, secrets or storage, with limits of memory and time. Until documents are supported there is no such parser.

## ARC-2 Components

| Layer | Crate | Owns |
|---|---|---|
| 0 | `nucifraga-contracts` | Types generated from the schemas; canonical JSON |
| 1 | `nucifraga-labels` | Labels and their lattice (FLW) |
| 2 | `nucifraga-ports` | Interfaces: clock, randomness, store, connection (looking and preparing), identity, secrets, record, knowledge |
| 2 | `nucifraga-calculation` | Exact and statistical operators (CAL) |
| 3 | `nucifraga-kernel` | Plan checking, envelope, levels, limits, the egress gate (PLA, CAP, LIM, MOD-5) |
| 4 | `nucifraga-authority` | Proposals, approvals, mandates, the protocol of ARC-2.7 (APR, MND) |
| 4 | `nucifraga-evidence` | Evidence, answers, verifier (EVD) |
| 5 | `nucifraga-memory` | Decisions, vocabulary, crafts (MEM, CRF) |
| 5 | `nucifraga-map` | Map and pages of things (MAP, THG) |
| 6 | `nucifraga-mind` | Understanding, planning, investigation, writing (UND, INV, BLD) |
| 6 | `nucifraga-watch` | Watches, advisor and signals (WCH, ADV, NTE) |
| 7 | `nucifraga-engine` | Missions, feeds, scheduling (RUN) |
| 7 | `nucifraga-outgoing` | The network that goes out: addresses, TLS, proxy and limits (THR-4.1, THR-4.2) |
| 8 | `nucifraga-models` | Model adapters (MOD) |
| 8 | `nucifraga-accipiter`, `-ceyx`, `-mergus`, `-menura`, `-ornis` | One connection each (CNX); that of Menura is its library |
| 8 | `nucifraga-packs` | Knowledge by language (EXP-2) |
| 8 | `nucifraga-identity`, `-store`, `-audit` | Adapters of their ports |
| 9 | `nucifraga-api`, `-mcp`, `-pieces` | Doors: translate, never decide |
| 10 | `nucifraga` | Configuration, wiring and commands |

- **ARC-2.1.** A crate depends only on crates of a lower layer, never on another of its own. `architecture/order.toml` holds the order and a test enforces it.
- **ARC-2.2.** Layers 0 to 6 perform no input or output, read no clock and generate no randomness.
- **ARC-2.3.** Each outside library is named by one crate only, behind a port or a narrow module. Except these, which `architecture/order.toml` lists with the crates that may name them: `serde`, `serde_json` and `zeroize`; `aws-lc-rs`, in `nucifraga-contracts` only for SHA-256, and in `-store`, `-identity` and `-audit`; `tokio` and `tracing`, only from layer 7 up; `hyper`, `hyper-util`, `rustls` and `tokio-rustls`, in `-api`, which receives, and in `-outgoing`, which goes out. Whatever calls outside does it through `-outgoing`: no other crate opens a connection. The separate verifier (`verify/`) is delivered and is no crate of the table: it names only `serde_json` and `aws-lc-rs`, and none of ours. It counts the crates of the table above and what is delivered: neither `xtask` nor what only the tests of a crate use, except the libraries of tests that depend on one person (TEC-4.5), which stay in one crate.
- **ARC-2.4.** **A new module, model provider or door** is a new crate of layer 8 or 9 plus one line in the wiring. It changes no lower layer. The crate of a connection brings its own file of capabilities with their schemas, its kinds of things and lines for the map, its keys of configuration and its double. The wiring joins them into the registry, which the kernel receives as a value. The registry stays closed by release, and its hash is in `version`.
- **ARC-2.5.** **What has to be trusted is small and is a list.** `labels`, `kernel` and `authority`, together under 12,000 lines without tests [Default]; and the modules of `engine`, `store`, `identity` and `audit` that `architecture/order.toml` marks as trusted, under 9,000 [Default], a figure that was 6,000 before the backup and the restore were written, and 6,500 before the record. Any change in them has the two reviews of FLU-1.3. `calculation` and `evidence` guard the truth of figures and are counted apart.
- **ARC-2.6.** **Below the adapters no code names a module.** A capability says its family (`figures`, `catalog`, `freshness`, `operation`, `screens`, `definitions`), and the table of PLA-2 is applied by families. A test adds an invented sixth module and changes nothing outside its crate and the wiring.
- **ARC-2.7.** **The protocol is a function.** Taking over, starting, calling, resolving, cancelling and braking are in `nucifraga-authority` as one pure function: from what the stream says and what has just happened, to the next step (write this, call this, ask this, abandon). The engine only carries it out. The models of RUN-3.6 and APR-4.9 are compared, step by step, with that same function.

## ARC-3 Growing

- **ARC-3.1.** Every replica is equal and holds no state that only it knows. Any replica can continue any mission.
- **ARC-3.2.** **Up to 1.0, one replica on a local directory.** That is enough for the reference load (OPS-4.1). Several replicas over an object store come after 1.0 (RDM-1.6). What prepares them is kept, because changing it later would change what is stored: the storage behind a port, events that are created once, the identifier of the replica in each event, and `feed`. **Up to 1.0 these are not built:** `storage.s3` and `cache.path`, the mark `alive-` and the rounds of STO-1.12, taking over the work of a live replica (RUN-2.1), and sharing missions between replicas (ARC-3.4). A replica takes over only the feeds that it finds at its start, when the lock proves that the one before is dead (STO-1.9). Where another rule speaks of an object store for the storage, or of several replicas at once, it speaks of then. No other server is added to grow.
- **ARC-3.3.** Work is divided by mission: one owner at a time, taken over by an event of its stream (RUN-2).
- **ARC-3.4.** Three lanes, each with its own capacity: `interactive`, `background` (deep missions), `watch` (watches, routines and rounds). A full lane never delays another. Of the places of a replica, three fifths are of `interactive`, one of `background` and one of `watch` [Default]. `interactive` may use the free places of the others; never the reverse. Each lane has the same share of the connections to each module and to each model. A replica with a free place takes a mission that waits in another: the oldest of the person who has the fewest running.
- **ARC-3.5.** One Nucifraga serves one environment of the platform: one Accipiter, at most one Ceyx, and the Mergus projects that feed it.

- **ARC-3.6.** **Conformance kit.** Every connection, model adapter and storage passes the same published suite for its port, with a simulated neighbor that fails in every way the port allows. Passing it is the condition to be added, whoever writes it.
- **ARC-3.7.** **Upgrade without stopping, after 1.0.** With several replicas, versions may be mixed during an upgrade: events are written in the older schema until every live replica announces the newer version. With one replica, the upgrade stops it for seconds and missions continue afterwards.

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
  4. no answer or notice has a figure without evidence, and what the AI writes freely is never shown as one (EVD-3.8);
  5. every plan ends within its limits.
- **ARC-5.2.** Each invariant has three independent checks: the type system or the build where it can express it; a property test or an exhaustive model; and an attack suite in which the model is replaced by an adversary.
- **ARC-5.3.** An invariant that cannot be checked is not promised.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Add a dependency from `nucifraga-kernel` to `nucifraga-models` | The build check fails naming both | ARC-1.5, ARC-2.1 |
| 2 | Start without a model configured | `/readyz` 200; a question answers `NUC_MOD_NONE` | ARC-1.2 |
| 3 | Kill the process during a mission and start it again | It goes on; no step repeated with effect | ARC-3.1 |
| 4 | Fill the `watch` lane | A question starts within its normal time | ARC-3.4 |
| 5 | Stop storage during a mission | No further call to any module | ARC-4 |
