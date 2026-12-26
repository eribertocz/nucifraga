# Upgrade

The examples go from 0.1.0 to an invented 0.1.1. A configuration that was good for the previous version stays good.

1. **Make a backup, with the name `before-0.1.1`, and check it:** [Back up and restore](backup.md). It is the only way back.
2. Download the new version and check it, as in the first step of [Install](install.md).
3. Stop Nucifraga, keep the program that you have, put the new one, look at the configuration with it, which starts nothing, and start:

**Linux**

```sh
mkdir new
tar -xzf nucifraga-0.1.1-linux-x86-64.tar.gz -C new
sudo systemctl stop nucifraga
sudo cp /usr/local/bin/nucifraga /usr/local/bin/nucifraga-previous
sudo install -m 755 new/nucifraga /usr/local/bin/nucifraga
sudo -u nucifraga nucifraga check --config /etc/nucifraga/nucifraga.toml
sudo systemctl start nucifraga
```

**macOS**

```sh
mkdir new
tar -xzf nucifraga-0.1.1-macos-arm64.tar.gz -C new
sudo launchctl bootout system/nucifraga
sudo cp /usr/local/bin/nucifraga /usr/local/bin/nucifraga-previous
sudo install -m 755 new/nucifraga /usr/local/bin/nucifraga
sudo -u _nucifraga nucifraga check --config /usr/local/etc/nucifraga/nucifraga.toml
sudo launchctl bootstrap system /Library/LaunchDaemons/nucifraga.plist
```

**Windows.** Stop it first with `Ctrl+C` in its window, and start it afterwards as always.

```powershell
Expand-Archive nucifraga-0.1.1-windows-x86-64.zip new
Copy-Item 'C:\Program Files\Nucifraga\nucifraga.exe' 'C:\Program Files\Nucifraga\nucifraga-previous.exe'
Copy-Item new\nucifraga.exe 'C:\Program Files\Nucifraga\nucifraga.exe'
& 'C:\Program Files\Nucifraga\nucifraga.exe' check --config 'C:\ProgramData\Nucifraga\nucifraga.toml'
```

**In a container**

```sh
docker load --input nucifraga-0.1.1-linux-x86-64.oci.tar
image=ghcr.io/eribertocz/nucifraga:0.1.1
docker run --rm --volume /etc/nucifraga:/etc/nucifraga:ro $image check --config /etc/nucifraga/nucifraga.toml
docker stop nucifraga
docker rm nucifraga
docker run --detach --name nucifraga --restart on-failure --read-only --stop-timeout 35 \
  --ulimit nofile=4096:4096 --publish 47403:47403 \
  --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga:/etc/nucifraga:ro \
  $image serve --config /etc/nucifraga/nucifraga.toml
```

The first start may take longer than the others: it converts what the previous version wrote.

## Go back to the previous version

A version does not read what a newer one wrote: it says so, and touches nothing. So going back is putting the previous program and
restoring the backup that you made before upgrading. **What was done after that backup is lost.**

**Linux**

```sh
sudo systemctl stop nucifraga
sudo install -m 755 /usr/local/bin/nucifraga-previous /usr/local/bin/nucifraga
sudo -u nucifraga nucifraga restore /mnt/backups/before-0.1.1 --config /etc/nucifraga/nucifraga.toml
sudo systemctl start nucifraga
```

**macOS**

```sh
sudo launchctl bootout system/nucifraga
sudo install -m 755 /usr/local/bin/nucifraga-previous /usr/local/bin/nucifraga
sudo -u _nucifraga nucifraga restore /Volumes/backups/before-0.1.1 --config /usr/local/etc/nucifraga/nucifraga.toml
sudo launchctl bootstrap system /Library/LaunchDaemons/nucifraga.plist
```

**Windows.** Stop it first with `Ctrl+C` in its window, and start it afterwards as always.

```powershell
Copy-Item 'C:\Program Files\Nucifraga\nucifraga-previous.exe' 'C:\Program Files\Nucifraga\nucifraga.exe'
& 'C:\Program Files\Nucifraga\nucifraga.exe' restore 'D:\backups\before-0.1.1' --config 'C:\ProgramData\Nucifraga\nucifraga.toml'
```

**In a container**

```sh
image=ghcr.io/eribertocz/nucifraga:0.1.0
docker stop nucifraga
docker rm nucifraga
docker run --rm --network none --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga:/etc/nucifraga:ro \
  --volume /mnt/backups:/mnt/backups $image restore /mnt/backups/before-0.1.1 --config /etc/nucifraga/nucifraga.toml
docker run --detach --name nucifraga --restart on-failure --read-only --stop-timeout 35 \
  --ulimit nofile=4096:4096 --publish 47403:47403 \
  --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga:/etc/nucifraga:ro \
  $image serve --config /etc/nucifraga/nucifraga.toml
```

When what is restored is right, `restore --keep` frees the space of what there was: [Back up and restore](backup.md).

## Which versions are corrected

Before 1.0, only the last one. [`SECURITY.md`](../../SECURITY.md) names it.

**When a version is withdrawn** because it has a serious failure, its page in
[the releases](https://github.com/eribertocz/nucifraga/releases) says so in its first line, with the version that corrects it,
and there is a notice in [the advisories](https://github.com/eribertocz/nucifraga/security/advisories). A published file is never
changed or deleted.

**Nucifraga does not go out to look for it,** because it connects to nothing that is not in its configuration. `ornis` reads the
notices and tells you. Without `ornis`, subscribe: in the page of the repository, **Watch**, **Custom**, **Releases** and
**Security alerts**.
