# Administration

## Purpose

State what the administrator governs and sees, without becoming an owner of others' data.

**Depends on:** `audit.md`, `privacy.md`, `../mind/models.md`, `../kernel/limits.md`.

## ADM-1 What is governed

- **ADM-1.1.** On one screen. **It decides:** role of each model and the classes it may receive; allowances of persons and roles; mandates allowed; programs; signals by module and kind; levels and risks raised; administrators accepted; brake. **It shows,** because they are of the configuration (CFG-1.4): models, prices, limit of the installation, MCP door and outside copy of the seals.
- **ADM-1.2.** Each change of policy shows its effect before being applied ("4 people will not be able to...") and is recorded with before and after. What reduces protection (a higher class for a provider or a program, fewer demands, releasing the brake) is signed with the administrator's passkey over the exact difference, and is told to every administrator.
- **ADM-1.3.** The installation may demand a second administrator for what reduces protection.
- **ADM-1.4.** Policy has safe defaults: with nothing configured, no data leaves, there are no mandates and everything asks.
- **ADM-1.5.** Nucifraga may explain a policy; it cannot propose reducing one.

## ADM-2 What is seen

- **ADM-2.1.** Health: each module, model and storage; delays; the brake; the age of the last outside copy; the result of the models' exams.
- **ADM-2.2.** Usage and cost in totals, by role, model and kind of mission. By person, only their consumption against their allowance.
- **ADM-2.3.** Quality in totals: answers corrected, unknowns by reason, changes undone, notices that were not useful. It says what to improve in definitions and data.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A new installation without configuration | Nothing leaves and nothing changes without asking | ADM-1.4 |
| 2 | "Nucifraga, let yourself use the outside model with rows" | Refused, with where a person does it | ADM-1.5, CAP-4.5 |
