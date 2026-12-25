# Calculation

## Purpose

State the only arithmetic Nucifraga does: a closed set of exact, tested operators over results with
receipts. No model takes part.

**Depends on:** `evidence.md`, `../kernel/plan.md`.

## CAL-1 Rules

- **CAL-1.1.** If Accipiter can compute it, Accipiter does. CAL exists for what compares or models results already obtained.
- **CAL-1.2.** Money and counts use exact decimals; statistics use floating point with a fixed order of operations, so that the same input gives the same bytes on every platform.
- **CAL-1.3.** Every value has unit, currency, period and grain. Operating on incompatible ones is an error, not a conversion.
- **CAL-1.4.** What cannot be added is not added: averages, distinct counts and rates are asked again to Accipiter at the right grain. What says it is `additivity` of the metric (Menura 1.8): it is added only when `additive`; when `semi_additive`, never across the field of `over`, and if `over` is not said, across none; otherwise it is asked again, or with its subtotals (ACC-1.11).
- **CAL-1.5.** Every result carries `nucifraga.calculation`: operator, version, inputs by receipt, parameters and hash. Anyone can repeat it with `nucifraga recalculate`.
- **CAL-1.6.** An empty, missing or partial input is stated and never taken as zero.

## CAL-2 Operators

| Family | Operators |
|---|---|
| Arithmetic | sum, difference, ratio, percentage change, share, rounding |
| Series | align, moving average, seasonal comparison, change point, usual variation |
| Explanation | split among segments; volume, mix and rate; bridge |
| Statistics | interval, comparison of two groups, association, correction for many tests |
| Projection | baselines, exponential smoothing, simple regression with stated drivers, interval |
| Trade | concentration, cohorts, retention, funnel, bought together, coverage of stock, pace to a goal, size of a test |
| Scenario | what-if over stated assumptions, sensitivity, threshold search |

- **CAL-2.1.** Adding an operator requires its definition, its limits, reference cases with known results and properties tested over random inputs.

## CAL-3 Splitting a change

- **CAL-3.1.** The split gives each factor the average of its effect over every order of change (Shapley). The parts add up exactly to the total, and no order is privileged.
- **CAL-3.2.** A split says where a change is, not why.

## CAL-4 Uncertainty

- **CAL-4.1.** A statistic is shown with its interval or not at all.
- **CAL-4.2.** With many comparisons, the rate of false findings is controlled at 5 % [Default] by Benjamini-Hochberg over all those examined; between dependent ones, by its Benjamini-Yekutieli form.
- **CAL-4.3.** Fewer data than the operator's minimum answers `NUC_CAL_TOO_FEW`, not a weak figure.
- **CAL-4.4.** What stands out and does not pass is not hidden: it is listed as "worth looking at, not proven", never as a cause.

## CAL-5 Projections

- **CAL-5.1.** A projection is shown only if it beat the simple baseline ("the same as last season") on past periods it had not seen. Otherwise the baseline is shown and it says so.
- **CAL-5.2.** Its interval comes from its own past errors, with the recent ones weighing more. The answer says how often reality fell inside, and if that is more than 5 points below what the interval promises, it is widened or not shown.
- **CAL-5.3.** It never goes further ahead than it was tested.
- **CAL-5.4.** A scenario separates in view what is data and what is assumption. Who assumed it is recorded. If it goes outside anything seen before, it warns.

## Codes

`NUC_CAL_UNIT`, `NUC_CAL_GRAIN`, `NUC_CAL_TOO_FEW`, `NUC_CAL_NOT_ADDITIVE`, `NUC_CAL_NO_SKILL`.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Random splits | The parts add up exactly to the change | CAL-3.1 |
| 2 | Add two currencies | `NUC_CAL_UNIT` | CAL-1.3 |
| 3 | Average of averages | `NUC_CAL_NOT_ADDITIVE`; asked again | CAL-1.4 |
| 4 | A series that is a random walk | The baseline, stating that nothing improves it | CAL-5.1 |
| 5 | The same calculation on every platform | The same bytes | CAL-1.2 |
