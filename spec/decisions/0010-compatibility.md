# 0010 Compatibility: none before 1.0, a whole major version from 1.0

**Rules:** DEL-6. The maintainer decided it on 2026-12-27, for every project of the platform.

## Decision

1. **Before 1.0,** what is replaced is withdrawn in the same version, with all its code. There is no converter and no command to convert. The old form is an ordinary error that says the file, the line and what to write.
2. **From 1.0,** what is replaced works, with a notice, until the next major version, which is the only one that withdraws, announced at least one minor version before.
3. **Always,** the data of whoever uses it passes to the new version, and what another project reads is not broken without a new version of its contract and without telling before.

## What it corrected

| Rule | What it said | Why it did not agree |
|---|---|---|
| CON-1.4 | A new major version of a contract lives together with the previous one for a minor version of the product | Before 1.0 there is one form; from 1.0, until the next major version |
| API-1.7 | What is withdrawn is announced one minor version before and at least 6 months | It let a minor version withdraw |
| DEL-4.6 | The configuration of the previous minor version stays valid | Before 1.0 a key may be withdrawn; the release sheet says which |
| CFG-1.1 | An unknown key suggests the nearest one | It did not ask for the file and the line |

## What stays, and why

Old events are converted when they are read (STO-4.5), before 1.0 too. They are data, and those of the record are signed and chained: to write them again would take away their proof, and to not read them would lose them. It is point 3 and not point 1. The code of 0.1 was searched for what exists only for compatibility on 2026-12-27, and nothing was found: no version was released before it.
