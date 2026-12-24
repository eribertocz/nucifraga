# Platform map

## Purpose

State how Nucifraga joins what the modules publish into one thread (VIS-1).

**Depends on:** `../connections/README.md`, `../behavior/identity.md`.

## MAP-1 The map

- **MAP-1.1.** Its points: source, load, table, relationship, field, metric, concept, model, publication, request, alarm, dashboard, panel, question, answer, decision, proposal, watch, craft. Keys and persons are not points. Its lines are only those a module or Nucifraga's own record states, each with its origin. No line is guessed by a model.
- **MAP-1.2.** It is a cache of references, without values, and can be rebuilt (STO-1.5).
- **MAP-1.3.** Each person walks only through points the owning module shows them. A hidden stretch says "there is something here you cannot see" only if the module itself says it; otherwise it does not appear.
- **MAP-1.4.** Two walks: back, "where does it come from?", and forward, "what depends on this?". The second feeds the impact of APR-3.4.
- **MAP-1.5.** A walk states where the thread is cut because a module does not publish that line.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | From a figure back to its load | Each step with the module that states it | MAP-1.1 |
| 2 | A reader without access to operations | The thread ends where their permission ends | MAP-1.3 |
