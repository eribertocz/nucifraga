# Back up and restore

**Make a backup each day,** on another disk or another computer: what is lost with a disk is what was done after the last one.

The orders of this page are written for Linux. In a container they are at [the end](#in-a-container).

## Make a backup

The first time, a folder in which the account of Nucifraga can write. If the disk of the backups is already in `/mnt/backups`, make one
inside it and use that one:

```sh
(
  set -ex
  sudo mkdir -m 750 /mnt/backups
  sudo chown nucifraga:nucifraga /mnt/backups
)
```

Each time. `2027-01-15` is an example, here and in the rest of the page: write the date of the day.

```sh
(
  set -ex
  sudo -u nucifraga /usr/local/bin/nucifraga backup /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
  sudo -u nucifraga /usr/local/bin/nucifraga verify-backup /mnt/backups/2027-01-15
)
```

It works with Nucifraga running or stopped, and the folder may be on a disk of the network. That of each backup has to be empty or not to exist, and only that account can read it.

- **The backup is encrypted, and does not have `storage.key`.** Keep that key apart: without it, no backup serves.
- **If something was damaged,** it says what, makes no backup, and says how to go on: [When something fails](problems.md).

To do it each night, in the file `/etc/cron.d/nucifraga`:

```
15 1 * * * nucifraga /usr/local/bin/nucifraga backup /mnt/backups/$(date +\%F) --config /etc/nucifraga/nucifraga.toml
```

Nucifraga does not delete old backups. Delete them yourself, whole folders, and never the only one that you have verified.

## Rehearse a restore

A backup that nobody restored is only a hope. This restores it apart, and touches nothing of what is in use, not even while
Nucifraga runs. It also proves that your `storage.key` opens it:

```sh
(
  set -ex
  sudo -u nucifraga /usr/local/bin/nucifraga restore /mnt/backups/2027-01-15 --to /var/tmp/rehearsal --config /etc/nucifraga/nucifraga.toml
  sudo rm -r /var/tmp/rehearsal
)
```

If it says `NUC_STO_KEY`, the backup may be [from before a change of key](problems.md#a-backup-from-before-a-change-of-key).

## Restore

**What was done after the backup is lost.** Verify it first, and stop Nucifraga:

```sh
(
  set -ex
  sudo systemctl stop nucifraga
  sudo -u nucifraga /usr/local/bin/nucifraga restore /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
  sudo systemctl start nucifraga
)
```

If the block stops at `restore`, Nucifraga stays stopped: correct what it says, or start it again with the last order.
With `NUC_STO_KEY`, the backup may be [from before a change of key](problems.md#a-backup-from-before-a-change-of-key).

What there was before is kept, and takes space, until you decide. With Nucifraga stopped:

| If | Order |
|---|---|
| What was restored is right: this deletes what there was before | `sudo -u nucifraga /usr/local/bin/nucifraga restore --keep --config /etc/nucifraga/nucifraga.toml` |
| It is not the right one: this brings back what there was before | `sudo -u nucifraga /usr/local/bin/nucifraga restore --undo --config /etc/nucifraga/nucifraga.toml` |

If it is cut in the middle, even by a power cut, start Nucifraga, which ends it, or repeat the same order. Do not delete anything
by hand in the folder of the data.

## Restore in another computer

You need only the backup and the `storage.key` with which it was made. It may have another system.

1. Install the same version, up to its second step: [Install](install.md).
2. Put the old `storage.key`, which has to be in the current folder, beside a new `audit.key`. **Only in a computer without keys of
   Nucifraga:** if it has them, the first order stops and nothing is touched, because without them its data could not be opened.

   ```sh
   (
     set -ex
     sudo mkdir -m 700 /etc/nucifraga/keys
     sudo /usr/local/bin/nucifraga keys new new-keys
     sudo mv new-keys/audit.key /etc/nucifraga/keys/audit.key
     sudo cp storage.key /etc/nucifraga/keys/storage.key
     sudo chmod 600 /etc/nucifraga/keys/storage.key
     sudo chown -R nucifraga:nucifraga /etc/nucifraga/keys
     sudo rm -r new-keys
   )
   ```

   The new `audit.key` serves: the old one is not needed.
3. Write the configuration, as in the fourth step.
4. Copy the backup to this computer, give it to the account of Nucifraga, restore it, and start:

   ```sh
   (
     set -ex
     sudo chown -R nucifraga:nucifraga /mnt/backups/2027-01-15
     sudo -u nucifraga /usr/local/bin/nucifraga restore /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
     sudo -u nucifraga /usr/local/bin/nucifraga serve --config /etc/nucifraga/nucifraga.toml
   )
   ```

## How long it takes

It depends on the disk, because Nucifraga waits until each file is safely written. What counts is how long your disk takes to do
that with a small file, and not how many megabytes it writes in a second.

| Disk | A small file | 1,000,000 files, 8.4 GB: backup | Verify | Restore |
|---|---|---|---|---|
| Virtual disk of a Linux server, ext4 | 0.17 ms | 7 minutes | 4 minutes | 8 minutes |
| macOS on Intel, a machine of our tests | 2.0 ms | 46 minutes, estimated | not measured | not measured |
| Windows, a virtual disk of our tests | 3.6 ms | 108 minutes, estimated | not measured | 114 minutes, estimated |

The first row was measured with this version, once, on a virtual server with 4 processors that was doing other work too. The order
below gave from 0.16 to 0.18 ms there. Its disk does not protect itself from a power cut as a common one does, so it is faster. The others are estimates from fewer files. With a disk of 0.6 ms or less, the aim is 30 minutes for
that backup and 60 for that restore.

**To measure yours,** in an empty folder of the same disk, on Linux and macOS. It writes 1,000 small files one by
one, deletes them, and says the median:

```sh
perl -e '
  use Time::HiRes "time"; use IO::Handle;
  for (1..1000) {
    my $begun = time;
    open my $file, ">", "measure-$_" or die "$!\n";
    print $file "x" x 4096; $file->flush;
    ($^O eq "darwin" ? fcntl($file, 51, 0) : $file->sync) or die "$!\n";
    close $file; push @times, time - $begun; unlink "measure-$_";
  }
  printf "%.2f ms\n", 1000 * (sort { $a <=> $b } @times)[500];'
```

On Windows, in PowerShell:

```powershell
$times = foreach ($number in 1..1000) {
  $clock = [Diagnostics.Stopwatch]::StartNew()
  $file = [IO.File]::Create("$PWD/measure-$number")
  $file.Write([byte[]]::new(4096), 0, 4096)
  $file.Flush($true)
  $file.Close()
  $clock.Elapsed.TotalMilliseconds
  Remove-Item "measure-$number"
}
"{0:N2} ms" -f ($times | Sort-Object)[500]
```

## In a container

With the names of [Install](install.md). The first time, a folder for its backups, of the user 65532:

```sh
(
  set -ex
  sudo mkdir -m 700 /mnt/backups-container
  sudo chown 65532:65532 /mnt/backups-container
)
```

This gives a short name to the orders of this section, only in that window:

```sh
in_container() {
  docker run --rm --network none --volume nucifraga:/var/lib/nucifraga \
    --volume /etc/nucifraga-container:/etc/nucifraga:ro --volume /mnt/backups-container:/mnt/backups \
    ghcr.io/eribertocz/nucifraga:0.1.0 "$@"
}
```

Each time:

```sh
(
  set -ex
  in_container backup /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
  in_container verify-backup /mnt/backups/2027-01-15
)
```

To restore:

```sh
(
  set -ex
  docker stop nucifraga
  in_container restore /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
  docker start nucifraga
)
```
