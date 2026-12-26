# Guide of Nucifraga 0.1

This version is the foundations: it is installed, checked, backed up, restored and withdrawn. **Nobody signs in yet**, and it
connects to nothing outside: no identity provider, no other module and no AI model. What comes with each version is in
[the roadmap](../../spec/roadmap.md).

| To | Read |
|---|---|
| Install it and start it | [Install](install.md) |
| Not lose anything | [Back up and restore](backup.md) |
| Change to another version, or go back | [Upgrade](upgrade.md) |
| Solve a failure | [When something fails](problems.md) |
| Take it away | [Withdraw it](withdraw.md) |

## How the orders of this guide are written

Paste each block whole. It shows each order before doing it, with a `+` (in Windows, not), and **it stops at the first one that fails**:
the last line with a `+` is the one that stopped it, and nothing after it was done. No block replaces a key, a secret, a
configuration nor the program that you had: it stops before.

If it stops at a `test` or a `mkdir`, what it names is there already, from another time. Look at what it is before deleting it. If it
stops in the middle, correct what it says and go on from that line, without its spaces, and not from the beginning.

If `ornis` installed it, `ornis` also starts it, backs it up, upgrades it and withdraws it. This guide is for doing it by hand.

**Reviewed by its own project; without an independent outside review.** To tell of a vulnerability in private, read
[`SECURITY.md`](../../SECURITY.md).
