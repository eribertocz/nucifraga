# 0003 Demand more evidence the more places are examined

**State:** approved with the part it belongs to (`approvals.md`), 2026-12-23. **Rules:** INV-4, CAL-3, CAL-4, CAL-5. **Program:** `models/chance.py`, 2,000 runs, invented data.

| Test | Result |
|---|---|
| Noise in 200 places, no correction | Invents a cause in 100 % of the runs |
| Noise in 200 places, with the correction | 5 % |
| One real cause of size 3, 4, 5 (in usual variations) | Found in 26 %, 65 %, 90 % |
| Exact split | 2,000 of 2,000 add up exactly |
| 90 % interval, stable series | Reality inside 90 % |
| 90 % interval, series growing more erratic | Reality inside 80 %: hence CAL-5.2 |

The price is explicit: weak real causes are missed more often. CAL-4.4 shows them as not proven.
