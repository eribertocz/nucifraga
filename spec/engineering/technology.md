# Technology

## Purpose

State the languages, libraries and services with which Nucifraga is built, and why each.

**Depends on:** `../architecture/overview.md`.

## TEC-1 Languages

| Part | Choice | Why |
|---|---|---|
| Service | Rust, edition 2024, compiler 1.100.1 | One program without a runtime to install; errors of memory and of concurrency found when compiling; the `Permit` (ARC-1.6) can be expressed in its types; the same as the other modules |
| Screens | TypeScript 7 and Svelte 5 | The same as Ceyx; small result, within the budget of a piece |
| Contracts | JSON Schema 2020-12, OpenAPI 3.1 | The same as the platform |
| Tools of the repository | Rust (`xtask`) | No second language to build |

- **TEC-1.1.** Python, Node or a database are not needed to use Nucifraga. Node is used only to build the screens.
- **TEC-1.2.** Nucifraga writes SQL, Polars, TOML and YAML (EXP) but carries neither DuckDB nor Polars: they run in Mergus and Accipiter.
- **TEC-1.3.** `unsafe` is forbidden. In code of the product, `unwrap`, `expect`, `panic`, indexing that may fail and arithmetic that may overflow are errors of the build.

## TEC-2 Libraries of the service

| Library | Version | Used for | Discarded |
|---|---|---|---|
| tokio | 1.54.2 | Concurrency, time, network | — |
| axum | 0.8.9 | HTTP server | A framework of agents: it hides the calls that the kernel must see |
| hyper, hyper-util | 1.13.1, 0.1.22 | HTTP client | reqwest: more than is needed |
| rustls, tokio-rustls, hyper-rustls | 0.23.49, 0.26.6, 0.27.11 | TLS. The authorities of the system come with `rustls-native-certs`, which `hyper-rustls` brings | OpenSSL: one more thing to patch on each system |
| aws-lc-rs | 1.20.0 | Encryption, signatures, hashes | Own cryptography: forbidden |
| serde, serde_json, toml | 1.0.230, 1.0.157, 1.2.3 | Documents and configuration | — |
| bigdecimal | 0.4.11 | Exact figures up to the 38 digits of the platform | Binary decimals: they do not add up. rust_decimal: it refuses more than 28 digits, and a sum of the platform is `decimal(38,s)` |
| libm | the one fixed in 0.4 | Statistics that give the same bytes on every system (CAL-1.2) | The functions of each system: they differ in the last digit |
| menura-core | the one of the newest supported Accipiter; with another installed, writing definitions waits | Validate, compare and migrate definitions (MEN-1.2) | Checks of our own: two truths |
| jiff | 1.1.1 | Dates and time zones, with their table inside | — |
| uuid | 1.29.3 | Identifiers | — |
| icu_normalizer, unicode-security | 2.4.0, 0.1.3 | Text; names that imitate others (THR-3.7) | — |
| zeroize | 1.9.2 | Erase secrets from memory | — |
| tracing | 0.1.45 | Logs, traces and measures | — |
| tracing-subscriber | 0.3.24 | Receives what `tracing` gives out, with only `registry` | A receiver of our own: the bookkeeping of spans among threads is easy to get wrong |
| opentelemetry, opentelemetry_sdk, opentelemetry-otlp, opentelemetry-http | 0.33.1, 0.33.1, 0.33.1, 0.33.1 | Send them to where the administrator says, by HTTP with Protobuf and with the client of `nucifraga-outgoing`, for which the last one has the interface. Only measures are sent; logs are read where they are written | gRPC: another client of the network |

Only for tests: proptest 1.12.0, jsonschema 0.66.0, loom 0.7.3.

- **TEC-2.1.** These versions were resolved and compiled together on 2026-12-23, on one Linux computer: some 130 packages with the indirect ones (without menura-core and libm), without OpenSSL, with licenses admitted by TEC-4.3. The other systems are proved by the CI of version 0.1. What the table changed later is proved by the issue that brought it (TEC-4.4).
- **TEC-2.2.** **What is written by us, and why:** object storage (few operations, with conditional writes that must be exact; its signature, AWS Signature Version 4, is over aws-lc-rs and is tried with the published vectors), verification of tokens and of the passkey's signature (over aws-lc-rs, with published test vectors), and the adapters of models. Each has less code than the library that would replace it, and none implements cryptography.
- **TEC-2.3.** **No library of agents, prompts or vectors.** The plan, the memory and the limits are the product.
- **TEC-2.4.** The kernel limits a figure to 38 digits on reading and rounds only where the calculation says it, with the rule written in its evidence.

## TEC-3 The rest

- **TEC-3.1.** **Screens:** Svelte 5, Vite 8, `@ark-ui/svelte` for accessible controls, `@tanstack/virtual-core` for long lists, Lucide icons, with the versions of Ceyx. Vitest, Playwright and axe for tests. No library of charts: figures are drawn by Ceyx (PCE-3.1).
- **TEC-3.2.** **Models.** Two adapters at first: the Anthropic messages format, and the chat format that local servers offer. Neither the name nor the version of a model is in the code: they are in the configuration, with their exam (MOD-3).
- **TEC-3.3.** **Local model.** Nucifraga does not include or start one. The administrator points it at a server of the company.
- **TEC-3.4.** **Storage:** a directory (STO-1). An S3-compatible store only for the outside copy (FMT-4.5) and, after 1.0, for the storage (ARC-3.2).
- **TEC-3.5.** **Search in memory and map:** exact words and synonyms of the model, with the index in memory. Vectors only when an exam shows that they find what this does not.
- **TEC-3.6.** **Tools of the release.** Only these, besides what the machines of the CI already have, and none is inside the program: `musl-tools` (its library, musl, MIT, is linked in the program of Linux); the action `actions/attest-build-provenance` (MIT), which signs with the identity of the workflow; `skopeo` (Apache-2.0), which sends the image; and the published `ornis-delivery`, which checks C6. The action is fixed by its commit, and `ornis-delivery` by the SHA-256 of its file.
- **TEC-3.7.** **What a machine of the CI downloads and runs has its SHA-256 kept in the repository,** and is compared before it is run or unpacked; if it does not agree, the job stops. `architecture/downloads.toml` has each one: name, version, address, SHA-256 for each platform, from which source the value was taken, and the day. The value is taken from a list whose signature was verified; where nobody publishes one, it says so, and that it was obtained by downloading it twice, from two machines. The compiler is one of them: the archives of its components, with the values of the signed manifest of its version. So are the packages of Python, with all that they bring, by the option of `pip` that asks for each hash. **What counts as kept already:** the libraries of `Cargo.lock`; the actions, by their commit; and the modules of Go, by the sum that the file of each module and its public register give. The only exceptions are `musl-tools`, because Ubuntu signs its packages and withdraws the old versions, so a kept value would break by itself; and what the machine of the CI already brings. A check finds in the workflows a download that is not in the list.
- **TEC-3.8.** **Against what the object store is tried.** In each change, against a double of ours, which answers as the published protocol says and also badly: twice, late, cut, after success, and without keeping the condition. Each week, against `versitygw` 1.12.0 (Apache-2.0) over a folder, installed with the Go of the machine: tried on 2026-12-31, it denies with 412 the second creation, also the other 15 of 16 at once. Nothing is paid for and no account is opened. The guide says that these are the ones tried; with another store, the start tries the condition by itself (FMT-4.9).

## TEC-4 Dependencies

- **TEC-4.1.** The list of direct ones is closed: adding one needs an issue that says what it replaces, who maintains it, its size and its license, and the approval of the maintainer.
- **TEC-4.2.** Exact versions with their hash. A new one waits 7 days, except for a security fix.
- **TEC-4.3.** Licenses: Apache-2.0, MIT, BSD, ISC, Zlib, Unicode-3.0, CC0, and MPL-2.0 only in tools. For typefaces, also OFL-1.1.
- **TEC-4.4.** Each week a robot proposes the updates. **Its proposal is only a notice and is never merged:** the author opens an issue with what is worth bringing, changes the table of TEC-2 first if the library is in it, and an implementer brings the update on its `issue-` branch, with the whole CI. The proposal is closed then, and a security fix goes before any other work. The dependency table of the platform, kept by `ornis`, is followed.
- **TEC-4.5.** **No library can leave us alone.** Each week the CI looks at every direct one: a security notice, a notice that it is abandoned, or a year without a release and without an answer to its issues opens an issue of the area at once. **Those that depend on one person** have their way out written, and are used in one single crate, behind a type of ours, so that changing them touches one place:

| Library | Way out |
|---|---|
| jiff (also of Menura and `ornis`) | Its fixed version kept by us, or by the platform, until another one is chosen: chrono is already declared abandoned |
| bigdecimal | A whole number of 128 bits with its scale, which holds 38 digits, written by us |
| hyper-util | The client of hyper with a small set of connections of ours |
| uuid (one owner in the registry, in an organization of several) | 16 random bytes with their form, written by us |
| jsonschema (only tests) | Another validator: no user has it |

  On 2026-12-24 every direct library, of the service and of the screens, had published in the last twelve months, and the public base of vulnerabilities (OSV) had none for the versions of TEC-2.
