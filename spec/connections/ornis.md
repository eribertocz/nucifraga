# Ornis: the installation

## Purpose

State what Nucifraga takes from the installer and how it helps its administrator.

**Depends on:** `README.md`, `../behavior/identity.md`.

## ORN-1 Rules

- **ORN-1.1.** Nucifraga does not need `ornis`: any installer can give the same bindings.
- **ORN-1.2.** It operates the installation by order of an administrator: state, people and roles, backups, restoring, updates, pause, address, provider, and growth, with CAP-4. Rescue and uninstalling stay on its console, by design. `ornis` offers no door for programs today, so until REQ-5.7 (to read) and REQ-5.12 (to act) it is `guide`: it explains what an update brings or why the installation is unhealthy, and the person does it on the console. Also with REQ-5.12, the acts that can give away or lose the whole installation (administrators, restoring, provider, opening to the internet, keys, the outside copy) are prepared here and **confirmed on a page of `ornis`**: so not even a compromised Nucifraga gets one signed by deceit.
- **ORN-1.3.** It never asks for, receives or shows a key, a one-time link or a rescue code.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | "Add Ana as an author", before REQ-5.7 | The steps, and nothing done | ORN-1.2 |
| 2 | The administrator pastes a one-time link | It is not stored, and they are advised to cancel it | ORN-1.3 |
| 3 | The same, with REQ-5.12 | A sheet; signed, `ornis` creates the invitation and sends it; its link is not seen here | ORN-1.2, ORN-1.3 |
