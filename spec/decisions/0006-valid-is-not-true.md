# 0006 Valid is not true

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Rules:** EXP-2, EXP-4. **Program:** `models/silent_errors.py` (DuckDB 2.0.1, Polars 2.2.0).

Nine common mistakes were written in SQL over invented data. None gave an error. The key noticed 1, the
totals 3, and a small example with the expected result all 9. So the example is a rule, not a courtesy.
The nine were chosen because they are known: others may exist that no check notices.

SQL and Polars also differ without warning: the sum of nothing is empty in one and zero in the other;
empty values go last in one and first in the other; -7//2 is -3 in one and -4 in the other.

While writing the program, two calls remembered from earlier versions of DuckDB no longer existed. Hence EXP-2.1.
