# 0002 The start of a change is an event, and the module has the last check

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Rules:** RUN-3.8, APR-4.6, APR-4.7, MND-2.6.

`models/authority_protocol.py` explores one proposal with two replicas, a person who cancels, a
revoked permission, the brake and another person who edits the target.

| Design | Violations found |
|---|---|
| Check, then send | After a confirmed cancel; over another's work; without permission; twice |
| Start reserved in the proposal's stream | Over another's work; without permission |
| The same, and the module checks state, permission and repetition | None |
| Mandate: count, then run | More uses than granted |
| Mandate: use reserved before running | None |

The model treats a revoked permission as known to the module at once. In truth a token issued
before lives up to one hour (IDN-4.3).
