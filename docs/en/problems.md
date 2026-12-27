# When something fails

Each error says what happened, what was not done and what to do now. Begin there. `nucifraga check` looks at the configuration and
the keys, and the last line of the log says why it did not start.

## The disk is full

Nucifraga goes on answering, but `/readyz` answers 503 and nothing new is written. What was confirmed is not lost.

1. Free space on that disk, or make it bigger. **Do not delete anything inside the folder of the data.** What `restore` kept from
   before, if what was restored is right, goes with `restore --keep`: [Back up and restore](backup.md).
2. In a few seconds it is ready again. If not, start it again.

If what is full is the disk of the backups, delete whole old backups, but never the only one that you have verified.

## `storage.key` is lost

**While Nucifraga still runs or its data is there, look for the copy** that you took out of the computer when you installed it, and
put it in its place. The right one is the one with which `nucifraga check` and the start give no error.

**If there is no copy, the content is lost, also that of every backup.** Nobody can open it, and neither can we. What is left is to
begin again: keep the old data apart, in case the key appears, and install it with new keys and an empty folder.

If somebody else may have read it, change it, with Nucifraga stopped:

```sh
(
  set -ex
  sudo /usr/local/bin/nucifraga keys new /etc/nucifraga/new-keys
  sudo chown -R nucifraga:nucifraga /etc/nucifraga/new-keys
  sudo -u nucifraga /usr/local/bin/nucifraga keys change /etc/nucifraga/new-keys/storage.key --config /etc/nucifraga/nucifraga.toml
)
```

Then write the new path in `storage.key` of the configuration, and start. If it is cut, the same order ends it. **Keep the old key:**
the backups made with it still need it.

## Something is in a place that a restore needs

The code is also `NUC_STO_DAMAGED`, but the text begins with those words, and the path is `replaced`. Move what has that
name out of the folder of the data. That alone needs no restore, and until then `restore` does not work there.

## A restore was left half done, and there is something that it does not expect

The code is also `NUC_STO_DAMAGED`. Something that the restore did not put is in the folder of the data, often because the browser of
files of the system left it. Move what the path names out of the folder of the data, without deleting it: in any other place inside it,
the restore may delete it. Then start Nucifraga or repeat the order, which finishes the restore. If another thing is named then, move
that one too. If it fails for another reason, restore the last backup that verifies in an empty folder, with `--to`, and put that folder
in `storage.path`.

If it was a restore with `--to`, the path is inside that directory: move it out of there. Only the same order, repeated, finishes it.

## The data is damaged

The code is `NUC_STO_DAMAGED`, with the path of what is damaged. What is damaged stays closed, and the rest works.

1. **Leave the folder of the data as it is,** and do not delete the backups that you have.
2. Look at the disk: what is damaged once is usually damaged again.
3. Look for the last backup that is right, with `nucifraga verify-backup`, and restore it: [Back up and restore](backup.md).
4. If you prefer to keep the rest and lose only what is damaged, make a backup with `--with-damage`: it copies everything as it is and
   notes what is damaged.

   ```sh
   sudo -u nucifraga /usr/local/bin/nucifraga backup /mnt/backups/with-damage --with-damage --config /etc/nucifraga/nucifraga.toml
   ```

## A backup is damaged

`nucifraga verify-backup` says so, and `restore` does not use it nor touches anything. Use another one. If it was copied from another
place, copy it again: the original may be right.

## The codes with which each order ends

| Code | Meaning |
|---|---|
| 0 | Done, or healthy |
| 1 | It could not be done; the reason is on the screen |
| 2 | The order was written wrongly |
| 3 | The configuration or a key is wrong |
| 4 | The data cannot be reached, is in use or is of a newer version |
| 5 | A verification found damage or a difference |

With `--json`, any order but `serve` answers in a form for programs.
