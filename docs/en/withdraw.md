# Withdraw it

In this order. The other modules of the platform go on the same, because none of them needs Nucifraga.

**1. Make the last backup and check it,** if you may want something of it some day: [Back up and restore](backup.md). Keep it apart
from `storage.key`, and keep both: one does not serve without the other.

**2. Stop it.**

| Linux | macOS | Container |
|---|---|---|
| `sudo systemctl disable --now nucifraga` | `sudo launchctl bootout system/nucifraga` | `docker stop nucifraga` and then `docker rm nucifraga` |

On Windows, `Ctrl+C` in its window, and delete its task of the Task Scheduler if you made one.

**3. Delete the program, its data and its keys.** If you installed it in other places, `storage.path`, `storage.key` and
`audit.signing_key` of the configuration say which. **Without `storage.key` nobody can open the data or its backups again.**

| | Linux | macOS | Windows |
|---|---|---|---|
| The program | `/usr/local/bin/nucifraga` | `/usr/local/bin/nucifraga` | `C:\Program Files\Nucifraga` |
| Its service | `/etc/systemd/system/nucifraga.service` | `/Library/LaunchDaemons/nucifraga.plist` | |
| Its data | `/var/lib/nucifraga` | `/usr/local/var/lib/nucifraga` | `C:\ProgramData\Nucifraga\data` |
| Its keys and its configuration | `/etc/nucifraga` | `/usr/local/etc/nucifraga` | `C:\ProgramData\Nucifraga` |
| Its log | in the journal of the system | `/usr/local/var/log/nucifraga` | |

On Linux:

```sh
(
  set -ex
  sudo rm -f /etc/systemd/system/nucifraga.service /usr/local/bin/nucifraga
  sudo find /usr/local/bin -name 'nucifraga-0*' -delete
  sudo rm -r /var/lib/nucifraga /etc/nucifraga
  sudo systemctl daemon-reload
  sudo userdel nucifraga
)
```

On macOS:

```sh
(
  set -ex
  sudo rm -f /Library/LaunchDaemons/nucifraga.plist /usr/local/bin/nucifraga
  sudo find /usr/local/bin -name 'nucifraga-0*' -delete
  sudo rm -r /usr/local/var/lib/nucifraga /usr/local/etc/nucifraga /usr/local/var/log/nucifraga
  sudo dscl . -delete /Users/_nucifraga
  sudo dscl . -delete /Groups/_nucifraga
)
```

On Windows, in PowerShell as administrator:

```powershell
Remove-Item -Recurse 'C:\Program Files\Nucifraga', 'C:\ProgramData\Nucifraga'
```

If you copied it each night, delete also `/etc/cron.d/nucifraga`.

In a container, `docker volume rm nucifraga` deletes the data, `docker rmi ghcr.io/eribertocz/nucifraga:0.1.0` the program, and the
keys and the configuration are in `/etc/nucifraga-container`.

What you downloaded and unpacked stays where you left it, as the folder `nucifraga-0.1.0`: delete it by hand.

**4. Delete also the backups,** wherever you left them, and the copies of the keys that you took out of this computer, if you do not
want to keep anything.

This version leaves nothing anywhere else: it connects to no provider and to no other module.
