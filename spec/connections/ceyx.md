# Ceyx: screens and dashboards

## Purpose

State how Nucifraga lives inside Ceyx and how it prepares dashboards there.

**Depends on:** `README.md`, `../kernel/approval.md`, `../mind/building.md`.

## CEY-1 As a program

- **CEY-1.1.** Dashboards are read and prepared through the program door with the person's token and the smallest scope.
- **CEY-1.2.** In the personal folder of the person Nucifraga applies edits (`prepare`). In a shared folder it uses `propose`, so that nothing changes until a person accepts it: with `ceyx:edit` Ceyx will allow nothing else there. What the parity ledger says of "Create" and "Edit" is the level in the personal folder (CAP-2.1). Until Ceyx releases that (`ceyx#828`), its scope does allow more, so what protects is the kernel. Editing directly there, or creating, needs the scope that orders (REQ-4.14) and is a `change`.
- **CEY-1.3.** Each edit names its base, so nobody's work is overwritten, and is tried before being applied.
- **CEY-1.4.** Publishing, restoring, deleting, permissions, links and administration are done by Nucifraga with the signature of the person (FMT-6.7), when Ceyx opens them to a program (REQ-4.4). Today its principle PRI-24 forbids it, and it is respected: `handoff`, opening the exact place with everything ready.
- **CEY-1.5.** A figure shown in Ceyx's panels comes from Ceyx and Accipiter, never copied by Nucifraga.

- **CEY-1.6.** **All of Ceyx.** Dashboards, tabs, layout, every chart, table, map and pivot, filters and their reach, drill, cross-filter, conditions, the reader's choices, personal views, look, library, folders, names, tags, endorsement, links, permissions, sessions, alerts, exports and administration. The list is not this sentence but the ledger: what Ceyx adds, enters by CAP-3.3.
- **CEY-1.7.** In an installation of `ornis`, the program door of Ceyx is off, its list of pieces is empty, and no key says which group may see a module (REQ-4.12, REQ-5.22). Until then the administrator writes the first two by hand, and only what does not need the third works: preparing dashboards, not living inside Ceyx; `nucifraga check --connections` says exactly what is missing.

## CEY-2 As a guest

- **CEY-2.1.** Nucifraga publishes a manifest with three pieces: a section, a side panel and commands. It adds none of its look, except the logo (PCE-7.3): it uses the host's design tokens.
- **CEY-2.2.** The piece has no token and no network. All goes through the host's relay.
- **CEY-2.3.** A mission lives in the server; the piece follows it by asking for events after a number, so a cut stream or a hidden panel loses nothing.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | Someone edits the same draft meanwhile | Ceyx refuses; it is built again on the new base | CEY-1.3 |
| 2 | "Publish it", before REQ-4.4 | The place opens in Ceyx, ready; the person publishes | CEY-1.4 |
| 3 | The panel is hidden for 10 minutes | On return, the whole progress is there | CEY-2.3 |
| 4 | "Publish it", with REQ-4.4 | One sheet; approved, it is published and read again | CEY-1.4, CAP-4.1 |
