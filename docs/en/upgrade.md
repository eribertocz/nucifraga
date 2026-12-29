# Upgrade

The examples go from 0.1.0 to an invented 0.1.1. **A configuration that was good for the previous version may not be good for the new one.**
Before upgrading, read in [the list of changes](../../CHANGELOG.md) what changed and how it is written now.

1. **Make a backup, with the name `before-0.1.1`, and check it:** [Back up and restore](backup.md). It is the only way back.
2. Download the new version and check it, as in the first step of [Install](install.md).
3. Paste the block of your system. It looks at whether the version that you have is 0.1.0, keeps its program as `nucifraga-0.1.0`, puts the
   new one, looks at the configuration with it, which starts nothing, starts, and shows the version that is left. **It stops at the first
   order that fails:** [how the orders are written](README.md).

**Linux**

```sh
(
  set -ex
  test "$(/usr/local/bin/nucifraga version)" = "nucifraga 0.1.0"
  test ! -e /usr/local/bin/nucifraga-0.1.0
  mkdir nucifraga-0.1.1
  tar -xzf nucifraga-0.1.1-linux-x86-64.tar.gz -C nucifraga-0.1.1
  sudo systemctl stop nucifraga
  sudo cp /usr/local/bin/nucifraga /usr/local/bin/nucifraga-0.1.0
  sudo install -m 755 nucifraga-0.1.1/nucifraga /usr/local/bin/nucifraga
  sudo -u nucifraga /usr/local/bin/nucifraga check --config /etc/nucifraga/nucifraga.toml
  sudo systemctl start nucifraga
  /usr/local/bin/nucifraga version
)
```

**macOS**

```sh
(
  set -ex
  test "$(/usr/local/bin/nucifraga version)" = "nucifraga 0.1.0"
  test ! -e /usr/local/bin/nucifraga-0.1.0
  mkdir nucifraga-0.1.1
  tar -xzf nucifraga-0.1.1-macos-arm64.tar.gz -C nucifraga-0.1.1
  sudo launchctl bootout system/nucifraga
  sudo cp /usr/local/bin/nucifraga /usr/local/bin/nucifraga-0.1.0
  sudo install -m 755 nucifraga-0.1.1/nucifraga /usr/local/bin/nucifraga
  sudo -u _nucifraga /usr/local/bin/nucifraga check --config /usr/local/etc/nucifraga/nucifraga.toml
  sudo launchctl bootstrap system /Library/LaunchDaemons/nucifraga.plist
  /usr/local/bin/nucifraga version
)
```

**Windows.** Stop it first with `Ctrl+C` in its window, and start it afterwards as always.

```powershell
& {
  $ErrorActionPreference = 'Stop'
  $folder = 'C:\Program Files\Nucifraga'
  if ((& "$folder\nucifraga.exe" version) -ne 'nucifraga 0.1.0') { throw 'nucifraga version' }
  if (Test-Path "$folder\nucifraga-0.1.0.exe") { throw "$folder\nucifraga-0.1.0.exe" }
  New-Item -ItemType Directory nucifraga-0.1.1
  Expand-Archive nucifraga-0.1.1-windows-x86-64.zip nucifraga-0.1.1 -ErrorAction Stop
  Copy-Item "$folder\nucifraga.exe" "$folder\nucifraga-0.1.0.exe"
  Copy-Item nucifraga-0.1.1\nucifraga.exe "$folder\nucifraga.exe"
  & "$folder\nucifraga.exe" check --config 'C:\ProgramData\Nucifraga\nucifraga.toml'
  if ($LASTEXITCODE) { throw 'check' }
  & "$folder\nucifraga.exe" version
}
```

**In a container.** Bring the new image first, by its digest, as in [Install](install.md#in-a-container): check
`nucifraga-0.1.1-release.json`, look for the digest of your processor with `grep -A 1 image_digest nucifraga-0.1.1-release.json`, and put it here:

```sh
(
  set -ex
  digest='image_digest'
  docker pull "ghcr.io/eribertocz/nucifraga@$digest"
  docker tag "ghcr.io/eribertocz/nucifraga@$digest" ghcr.io/eribertocz/nucifraga:0.1.1
)
```

In a closed network, in place of those orders, unpack the file `.oci.tar` and give it to Docker:

```sh
(
  set -ex
  mkdir nucifraga-image-0.1.1
  tar -xf nucifraga-0.1.1-linux-x86-64.oci.tar -C nucifraga-image-0.1.1
  skopeo copy oci:nucifraga-image-0.1.1:0.1.1 docker-daemon:ghcr.io/eribertocz/nucifraga:0.1.1
)
```

Then:

```sh
(
  set -ex
  test "$(docker exec nucifraga /usr/local/bin/nucifraga version)" = "nucifraga 0.1.0"
  docker image inspect --format ok ghcr.io/eribertocz/nucifraga:0.1.1
  docker run --rm --volume /etc/nucifraga-container:/etc/nucifraga:ro ghcr.io/eribertocz/nucifraga:0.1.1 check --config /etc/nucifraga/nucifraga.toml
  docker stop nucifraga
  docker rm nucifraga
  docker run --detach --name nucifraga --restart on-failure --read-only --stop-timeout 35 \
    --ulimit nofile=4096:4096 --publish 47403:47403 \
    --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga-container:/etc/nucifraga:ro \
    ghcr.io/eribertocz/nucifraga:0.1.1 serve --config /etc/nucifraga/nucifraga.toml
  docker exec nucifraga /usr/local/bin/nucifraga version
)
```

The first start may take longer than the others: it converts what the previous version wrote.

## Go back to the previous version

A version does not read what a newer one wrote: it says so, and touches nothing. So going back is putting the previous program and
restoring the backup that you made before upgrading. **What was done after that backup is lost.**

**Linux**

```sh
(
  set -ex
  test "$(/usr/local/bin/nucifraga version)" = "nucifraga 0.1.1"
  test -e /usr/local/bin/nucifraga-0.1.0
  sudo systemctl stop nucifraga
  sudo install -m 755 /usr/local/bin/nucifraga-0.1.0 /usr/local/bin/nucifraga
  sudo -u nucifraga /usr/local/bin/nucifraga restore /mnt/backups/before-0.1.1 --config /etc/nucifraga/nucifraga.toml
  sudo systemctl start nucifraga
  /usr/local/bin/nucifraga version
)
```

**macOS**

```sh
(
  set -ex
  test "$(/usr/local/bin/nucifraga version)" = "nucifraga 0.1.1"
  test -e /usr/local/bin/nucifraga-0.1.0
  sudo launchctl bootout system/nucifraga
  sudo install -m 755 /usr/local/bin/nucifraga-0.1.0 /usr/local/bin/nucifraga
  sudo -u _nucifraga /usr/local/bin/nucifraga restore /Volumes/backups/before-0.1.1 --config /usr/local/etc/nucifraga/nucifraga.toml
  sudo launchctl bootstrap system /Library/LaunchDaemons/nucifraga.plist
  /usr/local/bin/nucifraga version
)
```

**Windows.** Stop it first with `Ctrl+C` in its window, and start it afterwards as always.

```powershell
& {
  $ErrorActionPreference = 'Stop'
  $folder = 'C:\Program Files\Nucifraga'
  if ((& "$folder\nucifraga.exe" version) -ne 'nucifraga 0.1.1') { throw 'nucifraga version' }
  Copy-Item "$folder\nucifraga-0.1.0.exe" "$folder\nucifraga.exe"
  & "$folder\nucifraga.exe" restore 'D:\backups\before-0.1.1' --config 'C:\ProgramData\Nucifraga\nucifraga.toml'
  if ($LASTEXITCODE) { throw 'restore' }
  & "$folder\nucifraga.exe" version
}
```

**In a container**

```sh
(
  set -ex
  test "$(docker exec nucifraga /usr/local/bin/nucifraga version)" = "nucifraga 0.1.1"
  docker image inspect --format ok ghcr.io/eribertocz/nucifraga:0.1.0
  docker stop nucifraga
  docker rm nucifraga
  docker run --rm --network none --volume nucifraga:/var/lib/nucifraga \
    --volume /etc/nucifraga-container:/etc/nucifraga:ro --volume /mnt/backups-container:/mnt/backups \
    ghcr.io/eribertocz/nucifraga:0.1.0 restore /mnt/backups/before-0.1.1 --config /etc/nucifraga/nucifraga.toml
  docker run --detach --name nucifraga --restart on-failure --read-only --stop-timeout 35 \
    --ulimit nofile=4096:4096 --publish 47403:47403 \
    --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga-container:/etc/nucifraga:ro \
    ghcr.io/eribertocz/nucifraga:0.1.0 serve --config /etc/nucifraga/nucifraga.toml
  docker exec nucifraga /usr/local/bin/nucifraga version
)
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
