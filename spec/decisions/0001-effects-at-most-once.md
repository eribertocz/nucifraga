# 0001 The module, not a lease, prevents a repeated change

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Rules:** RUN-2, RUN-3.

The first draft asked the module after a crash and tried again when it said "not done". An
exhaustive model (`models/effect_protocol.py`: two replicas, two attempts, two crashes) found an
order in which the change happens twice: a replica pauses, another asks and hears "not done", and
the first call arrives late.

| Design | States | Most effects |
|---|---|---|
| Ask, then try again | 16,354 | 2 |
| Ask; when unsure, stop and tell a person | 3,364 | 1 |
| A key or expected state checked by the module, then try again | 14,436 | 1 |

Chosen: the third where the module offers a guard, the second elsewhere. The model is a proof
within its bounds and of the design, not of the code; the code has its own tests.
