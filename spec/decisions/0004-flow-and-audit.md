# 0004 Influence without words, and a record that can be cut

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Rules:** FLW-2.5, AUD-2. **Programs:** `models/flow_attack.py`, `models/audit_chain.py`.

**Influence.** Every plan of up to 3 steps over a small set of operations was run twice, changing only
the hostile text. Following only the values that are copied, the hostile text changed the result
and passed as clean in 1,558 of 12,688 plans, through branches. With FLW-2.5, in none.

**Record.** What passes unnoticed for somebody who controls the storage but not the key:

| Design | Unnoticed |
|---|---|
| Numbers only | All 5 attacks tried |
| Chain of hashes | 4 |
| Chain and sealed | Cutting the end; going back to an earlier seal |
| The same, and the last seal kept outside | Only what came after the last outside copy |

The programs test the design in small cases, not the final code.
