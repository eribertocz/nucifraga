# 0011 The record, as 0.2 builds it

**Rules:** FMT-3.6, FMT-3.8, FMT-4, AUD-1.5, AUD-1.6, AUD-2.5, STO-4.10, ARC-2.3, TEC-3.7, TEC-3.8, TST-2.4, DEL-1.2. Decided by the author of 0.2 on 2026-12-31.

| Point | Decision | Why, and what was discarded |
|---|---|---|
| What an act is | A closed list of 15 acts, each with what it carries, by type | A free list of pairs: a text or a figure would fit in it |
| Who records what a command does | The command, in a chain of its own; that of a restore, inside what is put in place | That the service writes it afterwards: a command that is never followed by a start would leave no trace. That the restore writes it at the end: a cut would lose it |
| The first start over 0.1 | `format` goes from 1 to 2, and nothing else is touched | Leaving it in 1: a backup of 0.1 would lose the packs of `audit` |
| The seal in a backup | Its number and its hash. A backup of 0.1 restores in 0.2 | Its signature: `verify-backup` has no key accepted from outside |
| Which key is believed | Those accepted from outside, and through changes that both keys signed; backwards, only for what came before the change | Only forwards: with the new key, the older record could not be verified. The same in both directions: a stolen key that was already replaced could go on signing |
| What follows a restore | The seal before in the storage, always; what is outside is joined by naming it. Each file has the replica in its name | To go on from the outside seal, with branches: two seals had the same name, and whoever had only the storage could cut its end |
| Where a chain begins | The seals say it (`first`) | A signed checkpoint: with a key already replaced, whole chains could be taken away |
| What `audit` loses while a backup is made | Nothing: they take turns | Taking the chain out of the copy: the restored record would be broken for ever |
| The files of each month in the outside place | There are none | They repeated what there already was, and two programs would have had to understand both |
| Which authorities are believed on going out | Those of the system and those of the file of the administrator | A list inside the program: it gets old with it, and its license is not of the admitted ones |
| Where the public keys are | In each seal | In `authority`: it does not exist until 0.3, and passing them there would be one more form |
| When the outside place begins later | With the next seal, with the whole list | Copying the old seals: their lists are no longer kept |
| The outside place in a directory | Written beside and renamed, with the lock of the storage as the only guard | Hard links, as in the storage: a disk of the network or a USB stick often has none |
| Old key of a backup | `restore --old-key`, which wraps the keys again before putting anything in place | A second configuration: it made two texts lie (#128) |
| Who opens connections | One crate, `nucifraga-outgoing` | Each crate its own client: THR-4.1 would be written several times, and a library named by several crates |
| Against what the object store is tried | A double of ours in each change, and `versitygw` each week | An account in a cloud: it is paid |
| What `nucifraga-verify` is | A program apart in files of its own, with `serde_json` and `aws-lc-rs` | Inside the file of the service: whoever audits would have to download the service |
| The feeds and the checkpoints of long streams | They wait for 0.4 | Building them now: nothing announces work or is read whole yet, so their content would be invented. The first version that uses them fixes it |
| The packs of `audit` and `seals` | They enter in 0.2 | Waiting for 0.4: `audit` expires by packs, so the expiry of the record could not be done |

**What would change it:** that the load of TST-2.4 fails at the reference load. Then `storage.md` is opened again before going on.
