# 0001 The module, not a lease, prevents a repeated change

**Rules:** RUN-2, RUN-3.

The obvious design asks the module after a crash and tries again when it says "not done". An
exhaustive model (`models/effect_protocol.py`: two replicas, two attempts, two crashes) found an
order in which the change happens twice: a replica pauses, another asks and hears "not done", and
the first call arrives late.

| Design | States | Most effects |
|---|---|---|
| Ask, then try again | 24,634 | 2 |
| Ask; when unsure, stop and tell a person | 4,620 | 1 |
| A key, or a state that never comes back, checked by the module, then try again | 20,798 | 1 |
| A state calculated from the content, which comes back when the person undoes (RUN-3.9) | 22,716 | 2 |

Chosen: the third where the module offers a guard, the second elsewhere. The model is a proof
within its bounds and of the design, not of the code; the code has its own tests.
