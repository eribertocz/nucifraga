# 0010 Compatibility: none up to 1.0, a whole major version after it

**Rules:** DEL-6. The maintainer decided it on 2026-12-27, for every project of the platform.

## Decision

1. **Up to 1.0, and 1.0 included, without exceptions,** what is replaced is withdrawn in the same version, with all its code. There is no converter and no command to convert. The old form is an ordinary error that says the file, the line and what to write.
2. **After 1.0,** what is replaced works, with a notice, until the next major version, which is the only one that withdraws, announced at least one minor version before. 2.0.0 has one form and one version of each contract, and its tests of compatibility begin again.
3. **Always,** the data of whoever uses it passes to the new version, and what another project reads is not broken without a new version of its contract and without telling before.

## What it corrected

| Rule | What it said | Why it did not agree |
|---|---|---|
| CON-1.4 | A new major version of a contract lives together with the previous one for a minor version of the product | Up to 1.0 there is one form; after it, until the next major version |
| API-1.7 | What is withdrawn is announced one minor version before and at least 6 months | It let a minor version withdraw |
| DEL-4.6 | The configuration of the previous minor version stays valid | Up to 1.0 a key may be withdrawn; the release sheet says which |
| CFG-1.1 | An unknown key suggests the nearest one | It did not ask for the file and the line |
| STO-4.5 | A release reads the events of every earlier version, and converts them each time that it reads them | It kept for ever the code that reads old forms. Now what is kept passes once, on upgrading |

## What is left of the old, and until when

Only the step that passes what is kept from the minor version before, because without it data would be lost, and C6 asks for it (DLV-11.1 of `ornis`). The next minor version deletes it. Whoever skips versions goes one by one.

## What is deleted in the code

The conversion of events on reading (`Conversion` and `convert` of `nucifraga-store`). It was built for 0.1 and nothing uses it. Nothing else was found that exists only for compatibility.
