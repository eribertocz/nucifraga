# Administration

## Purpose

State what the administrator governs and sees, without becoming an owner of others' data.

**Depends on:** `audit.md`, `privacy.md`, `../mind/models.md`, `../kernel/limits.md`.

## ADM-1 What is governed

- **ADM-1.1.** On one screen. **It decides:** role of each model and the classes it may receive; allowances of persons and roles; mandates allowed; programs; signals by module and kind; levels and risks raised; administrators accepted; brake. **It shows,** because they are of the configuration (CFG-1.4): models that are in it, limit of the installation, MCP door and outside copy of the seals.
- **ADM-1.2.** Each change of policy shows its effect before being applied ("4 people will not be able to...") and is recorded with before and after. What reduces protection (a higher class for a provider or a program, fewer demands, releasing the brake) is signed with the administrator's passkey over the exact difference, and is told to every administrator.
- **ADM-1.3.** The installation may demand a second administrator for what reduces protection.
- **ADM-1.4.** Policy has safe defaults: with nothing configured, no data leaves, there are no mandates and everything asks.
- **ADM-1.5.** Nucifraga may explain a policy; it cannot propose reducing one.
- **ADM-1.6.** **Connecting without a terminal.** An administrator connects a model, and what `ornis` cannot know (the credential of Mergus, where the definitions of Menura are), on the screen: it is tried, shows what it could send and costs, and is signed with the passkey. The secret is written once, is kept encrypted (FMT-5.1), is never shown again, and does not go in a backup. It may also be in the file (CFG-2); if a name is in both, what was signed on the screen wins, and it is said. What is connected here, without its secret, is part of the signed policy (FMT-4.6): after a restore, a connection whose secret is missing stays off and asks for it. The limit of tokens is asked with the first model; if the file also has one, the lower one counts.

## ADM-2 What is seen

- **ADM-2.1.** Health: each module, model and storage; delays; the brake; the age of the last outside copy; the result of the models' exams.
- **ADM-2.2.** Usage and cost in totals, by role, model and kind of mission. By person, only their consumption against their allowance.
- **ADM-2.3.** Quality in totals: answers corrected, unknowns by reason, changes undone, notices that were not useful. It says what to improve in definitions and data.
- **ADM-2.4.** **Asking for help.** Every error and every answer has "Ask for help": it shows exactly what would be handed over (the number, code, instant, version, kind of mission, steps with their times and codes, modules and versions), without question, names or figures. The person may add their question if they want. It goes to the tray of the administrators, and nowhere else. An administrator writes a number and sees that same thing.
- **ADM-2.5.** `nucifraga support <file>` writes a file with versions, results of `check`, names of the configured keys without their values, and the last 1,000 log lines, shown before it is saved. The service keeps its last 1,000 log lines in memory; without a service running, the file says that they are missing. Nothing is sent. The diagnostic record of STO-2.3 is asked for and accepted on the screen of ADM-2.4.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A new installation without configuration | Nothing leaves and nothing changes without asking | ADM-1.4 |
| 2 | "Nucifraga, let yourself use the outside model with rows" | Refused, with where a person does it | ADM-1.5, CAP-4.5 |
