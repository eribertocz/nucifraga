# Nucifraga specification

Nucifraga is the intelligence of the Ornis platform: it understands what a person wants, uses
every module of the platform as its tools, proves what it states and changes nothing without a
person's authority. This specification is normative for it.

> There is no code yet. What is still to be proved, or only the maintainer can decide, is in
> [`decisions/open.md`](decisions/open.md). Which rules enter each version is in
> [`../coverage/`](../coverage/), and what 0.1 builds, in [`../plans/0.1.md`](../plans/0.1.md).

## How to read it

- **Everybody** starts with [`01-vision.md`](01-vision.md) and [`02-principles.md`](02-principles.md).
- **Implementers** read `02-principles.md`, `engineering/standards.md` and the files their issue lists. Nothing else.
- **The specification author** reads everything.
- **How we work,** and what only the maintainer does: [`engineering/development-workflow.md`](engineering/development-workflow.md).
- `roadmap.md`, `requests.md` and `decisions/` explain order and reasons; rules win over them.

| Part | Question it answers |
|---|---|
| `architecture/` | What are the pieces, and who may depend on whom? |
| `kernel/` | What decides, without any AI, what may happen? |
| `mind/` | How does it understand, investigate, advise, calculate, remember and watch? |
| `connections/` | How does it use each module? |
| `behavior/` | Identity, privacy, audit, administration, errors and the law on AI |
| `doors/` | How do people and programs reach it? |
| `contracts/` | Which documents does it publish? |
| `security/` | What can go wrong on purpose, and what stops it? |
| `engineering/` | How is it built, tested and released? |
| `reference/` | Configuration, parity ledger, codes and texts. [`INDEX.md`](INDEX.md) lists every rule with its file |

## CNV-1 Conventions

- **CNV-1.1.** MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are used as in RFC 2119 and RFC 8174. Departing from a SHOULD requires a written reason.
- **CNV-1.2.** Every item `PREFIX-n.m` is a rule. A rule in the present tense without an obligation word states what MUST hold. Other text is explanation.
- **CNV-1.3.** An identifier is stable: never renumbered, never reused. The number of a removed rule is not used again.
- **CNV-1.4.** Every product rule MUST have a test whose name contains its identifier. Rules of `engineering/`, `roadmap.md` and this file are checked by CI or by review.
- **CNV-1.5.** Every file states its purpose, the files it depends on, its rules and its test cases. A file never exceeds 500 lines.
- **CNV-1.6.** Marks: **[Default]**, a value the specification author chose and the maintainer may change; an installation can change it only if it has a key in `reference/configuration.md` or a place in the policy. **[Target]**, a number not yet measured; **[To verify]**, checked before the rule is implemented; **[Checked]**, with where and when. What waits for a neighbor names its request (`requests.md`).
- **CNV-1.7.** Everything in the repository is in English. Texts a person reads come from a catalog in Spanish and English.
- **CNV-1.8.** Codes have the form `NUC_<AREA>_<NAME>`. A neighbor's code passes through unchanged, in its own form.
- **CNV-1.9.** No commercial business intelligence product, and no competitor of the platform, is named, except as the source of evidence in `decisions/`.

## CNV-2 Prefixes

| Prefix | Subject | Prefix | Subject |
|---|---|---|---|
| VIS | Vision | MAP | Platform map |
| PRI | Principles | CNX | Connections in general |
| ARC | Architecture | ACC, CEY, MER, MEN, ORN | Each module |
| STO | Storage | ONT | Ontology |
| RUN | Mission engine | IDN | Identity |
| PLA | Plan language | PRV | Privacy |
| CAP | Capabilities and parity | AUD | Audit |
| FLW | Information flow | ADM | Administration |
| APR | Proposals and approval | ERR | Errors |
| MND | Mandates | API, MCP, PCE | Doors |
| LIM | Limits and budgets | XPR | Experience |
| UND | Understanding | CON | Contracts |
| INV | Investigation | DEL | Delivery (C6) |
| CAL | Calculation | THR | Threat model |
| EVD | Evidence and answers | ENG, TEC, TST, CIN, PRF, FLU | Engineering |
| MOD | Models | CFG | Configuration |
| MEM | Memory and decisions | RDM | Roadmap |
| CRF | Crafts | REQ | Requests |
| EXP | Expertise by language | ADV | Advisor |
| FMT | Formats | OPS | Operation |
| CNV | These conventions | TXT | Texts |
| NTE | Signals | THG | Things: modules without screens |
| WCH | Watches | BLD | Building |
