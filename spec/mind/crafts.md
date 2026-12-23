# Crafts

## Purpose

State how a solved mission becomes a tested procedure that others can use.

**Depends on:** `memory.md`, `../kernel/plan.md`.

## CRF-1 A craft

- **CRF-1.1.** A craft is a plan with typed blanks, an explanation, its limits, test cases and an owner. It is data, never code or free instructions.
- **CRF-1.2.** Nucifraga may propose one from missions that ended well. A person with the author role reviews and approves each version.
- **CRF-1.3.** It carries no permission: it runs with those of whoever uses it, and its changes need approval as any other.
- **CRF-1.4.** Its tests run again when a module, a model or Nucifraga changes. If one fails, it is suspended and its owner is told.
- **CRF-1.5.** Crafts are shared between installations only as a signed file, reviewed and approved again where it arrives.
- **CRF-1.6.** The release brings a first set: monthly close, fall of a metric, failed load, stock at risk, quality of a source.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A reader uses a craft made by an administrator | It obtains only what the reader may see | CRF-1.3 |
| 2 | A metric it uses is renamed | Suspended, with the reason | CRF-1.4 |
