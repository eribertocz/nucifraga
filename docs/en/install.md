# Install

You need one computer with one of these systems, and nothing else: no Python, no Node and no database.

| System | File |
|---|---|
| Linux, 64-bit x86 | `nucifraga-0.1.0-linux-x86-64.tar.gz` |
| Linux, 64-bit ARM | `nucifraga-0.1.0-linux-arm64.tar.gz` |
| macOS 14 or later, Apple silicon | `nucifraga-0.1.0-macos-arm64.tar.gz` |
| macOS 14 or later, Intel | `nucifraga-0.1.0-macos-x86-64.tar.gz` |
| Windows 11 or Windows Server 2022 | `nucifraga-0.1.0-windows-x86-64.zip` |
| Containers | [Apart, below](#in-a-container) |

Its data needs a disk of the computer itself, with ext4, XFS, APFS or NTFS. A disk of the network does not serve for the data,
and does serve for the backups.

On Linux the program has inside everything that it needs, so that it works in any distribution and in an image with nothing else.
That has a cost: with 10,000 small files, a backup took from 2.3 to 2.6 seconds, and from 1.6 to 1.9 a build that uses the
library of the system. While it only answers, nobody notices.

**Each block stops at the first order that fails, and replaces nothing that is there:** [how the orders are written](README.md).

## 1. Download it and check it

From [the releases](https://github.com/eribertocz/nucifraga/releases), download the file of your system, the one with the same
name and `.sigstore.json` at the end, and `nucifraga-0.1.0-sha256sums.txt`. Put them in the same folder.

**That it arrived whole.** The number has to be the one of its line in `nucifraga-0.1.0-sha256sums.txt`:

| System | Order |
|---|---|
| Linux | `sha256sum nucifraga-0.1.0-linux-x86-64.tar.gz` |
| macOS | `shasum -a 256 nucifraga-0.1.0-macos-arm64.tar.gz` |
| Windows, in PowerShell | `Get-FileHash nucifraga-0.1.0-windows-x86-64.zip` |

**That it is ours.** With the [GitHub client](https://cli.github.com), in any system:

```sh
gh attestation verify nucifraga-0.1.0-linux-x86-64.tar.gz \
  --bundle nucifraga-0.1.0-linux-x86-64.tar.gz.sigstore.json \
  --repo eribertocz/nucifraga \
  --signer-workflow eribertocz/nucifraga/.github/workflows/release.yml \
  --source-ref refs/tags/v0.1.0
```

If either of the two fails, do not install it.

## 2. Put it in its place

| | Linux | macOS | Windows |
|---|---|---|---|
| The program | `/usr/local/bin/nucifraga` | `/usr/local/bin/nucifraga` | `C:\Program Files\Nucifraga\nucifraga.exe` |
| The configuration and the keys | `/etc/nucifraga` | `/usr/local/etc/nucifraga` | `C:\ProgramData\Nucifraga` |
| The data | `/var/lib/nucifraga` | `/usr/local/var/lib/nucifraga` | `C:\ProgramData\Nucifraga\data` |

They may be others: the configuration says where the data and the keys are. The rest of this page uses those of Linux.

**Linux.** It runs with an account of its own, which can do nothing else:

```sh
(
  set -ex
  test ! -e /usr/local/bin/nucifraga
  mkdir nucifraga-0.1.0
  tar -xzf nucifraga-0.1.0-linux-x86-64.tar.gz -C nucifraga-0.1.0
  sudo useradd --system --home-dir /var/lib/nucifraga --shell /usr/sbin/nologin nucifraga
  sudo mkdir -m 750 /etc/nucifraga
  sudo chown root:nucifraga /etc/nucifraga
  sudo mkdir -m 700 /var/lib/nucifraga
  sudo chown nucifraga:nucifraga /var/lib/nucifraga
  sudo install -m 755 nucifraga-0.1.0/nucifraga /usr/local/bin/nucifraga
  /usr/local/bin/nucifraga version
)
```

**macOS.** The same, with an account that begins with `_` as those of the system. It stops if somebody has already that
name or the number 390: then use another number under 500, in all the places. On Intel, the file is that of
`macos-x86-64`.

```sh
(
  set -ex
  test ! -e /usr/local/bin/nucifraga
  test -z "$(dscl . -list /Users UniqueID | grep -E '^_nucifraga | 390$')"
  test -z "$(dscl . -list /Groups PrimaryGroupID | grep -E '^_nucifraga | 390$')"
  mkdir nucifraga-0.1.0
  tar -xzf nucifraga-0.1.0-macos-arm64.tar.gz -C nucifraga-0.1.0
  sudo dscl . -create /Groups/_nucifraga PrimaryGroupID 390
  sudo dscl . -create /Users/_nucifraga UniqueID 390
  sudo dscl . -create /Users/_nucifraga PrimaryGroupID 390
  sudo dscl . -create /Users/_nucifraga UserShell /usr/bin/false
  sudo dscl . -create /Users/_nucifraga NFSHomeDirectory /var/empty
  sudo mkdir -p /usr/local/bin /usr/local/etc /usr/local/var/lib /usr/local/var/log
  sudo mkdir -m 750 /usr/local/etc/nucifraga
  sudo chown root:_nucifraga /usr/local/etc/nucifraga
  sudo mkdir -m 700 /usr/local/var/lib/nucifraga
  sudo chown _nucifraga:_nucifraga /usr/local/var/lib/nucifraga
  sudo install -m 755 nucifraga-0.1.0/nucifraga /usr/local/bin/nucifraga
  /usr/local/bin/nucifraga version
)
```

If macOS says that it cannot check the program, and you did check it in the first step, this lets it start:
`sudo xattr -d com.apple.quarantine /usr/local/bin/nucifraga`.

**In the rest of the guide, on macOS,** write `_nucifraga` where the orders say `-o nucifraga`, `-g nucifraga`, `-u nucifraga` or
`nucifraga:nucifraga`, and the places of its column.

**Windows.** In PowerShell as administrator, with the account that will use it. `icacls` leaves the folder of the keys and of the
data only for that account and the administrators:

```powershell
& {
  $ErrorActionPreference = 'Stop'
  New-Item -ItemType Directory nucifraga-0.1.0
  Expand-Archive nucifraga-0.1.0-windows-x86-64.zip nucifraga-0.1.0 -ErrorAction Stop
  New-Item -ItemType Directory 'C:\Program Files\Nucifraga'
  New-Item -ItemType Directory 'C:\ProgramData\Nucifraga'
  icacls 'C:\ProgramData\Nucifraga' /inheritance:r /grant:r "${env:USERNAME}:(OI)(CI)F" '*S-1-5-32-544:(OI)(CI)F'
  if ($LASTEXITCODE) { throw 'icacls' }
  Copy-Item nucifraga-0.1.0\nucifraga.exe 'C:\Program Files\Nucifraga'
}
```

This gives the program its short name, only in that window:

```powershell
Set-Alias nucifraga 'C:\Program Files\Nucifraga\nucifraga.exe'
```

**In the rest of the guide, on Windows,** the orders are the same without `sudo -u nucifraga` nor `sudo`, with the places of its
column. Those that begin with `install`, `mkdir` or `chown` are not needed, nor `set -ex`.

`nucifraga version` answers `nucifraga 0.1.0`.

## 3. Make its keys

```sh
(
  set -ex
  sudo /usr/local/bin/nucifraga keys new /etc/nucifraga/keys
  sudo chown -R nucifraga:nucifraga /etc/nucifraga/keys
)
```

It makes two files:

| File | What it is for | If it is lost |
|---|---|---|
| `storage.key` | Opens everything that is kept | The content is lost, also that of the backups. Nobody can recover it |
| `audit.key` | Will sign the record, from 0.2 | Another one is made |

**Before the first start, copy both files outside this computer,** and never beside the backups: a backup without `storage.key`
does not serve, and whoever has both can read everything. Only the administrator and the account of Nucifraga can read them. This
leaves a copy for you in the folder `nucifraga-keys`:

```sh
(
  set -ex
  mkdir -m 700 nucifraga-keys
  sudo cp /etc/nucifraga/keys/storage.key /etc/nucifraga/keys/audit.key nucifraga-keys
  sudo chown -R "$(id -u):$(id -g)" nucifraga-keys
)
```

Take that folder to another computer or to a USB stick, and delete it from this one: `rm -r nucifraga-keys`.

On Windows, copy the folder `C:\ProgramData\Nucifraga\keys`, and look at whether only the account of Nucifraga can open it.

## 4. Write its configuration

Only the administrator writes in that folder. `sudoedit /etc/nucifraga/nucifraga.toml` opens the file, and it has to say:

```toml
language = "en"

[server]
address = "http://localhost:47403"

[storage]
path = "/var/lib/nucifraga"
key = { file = "/etc/nucifraga/keys/storage.key" }

[audit]
signing_key = { file = "/etc/nucifraga/keys/audit.key" }

[[identity.issuers]]
id = "company"
issuer = "https://id.example.com"
client_id = "nucifraga"
client_secret = { file = "/etc/nucifraga/client.secret" }
```

The last part is the identity provider of your company. It has to be written, although this version does not connect to it: it
begins to be used in 0.3. If you do not have it yet, leave those values and write anything in the file of the secret:

```sh
(
  set -ex
  sudo sh -c 'umask 077; set -C; echo later > /etc/nucifraga/client.secret'
  sudo chown nucifraga:nucifraga /etc/nucifraga/client.secret
)
```

On Windows, `New-Item 'C:\ProgramData\Nucifraga\client.secret' -Value later`, and write each path between single quotes: `'C:\ProgramData\Nucifraga\data'`. Every key is in
[the reference](../../spec/reference/configuration.md).

**For other computers to reach it,** it needs a certificate. Without one it only listens on the computer itself. **This takes the place
of the `[server]` that there is in the file:** with two, it is not valid.

```toml
[server]
address = "https://nucifraga.example.com:47403"
listen_address = "0.0.0.0"
listen_port = 47403
tls_certificate = "/etc/nucifraga/tls.crt"
tls_key = "/etc/nucifraga/tls.key"
```

Copy the certificate and its key to those two paths, with `sudo cp`. Then leave them to the account of Nucifraga, which has to be able to
read them:

```sh
(
  set -ex
  sudo chown nucifraga:nucifraga /etc/nucifraga/tls.crt /etc/nucifraga/tls.key
  sudo chmod 600 /etc/nucifraga/tls.crt /etc/nucifraga/tls.key
)
```

In Linux, only the administrator may listen on a port under 1024, such as 443. If persons have to reach it without writing a port,
put it behind the proxy of your company. When the certificate is renewed, copy the new files over those, also with
`sudo cp`: it is used in a minute, without stopping anything.

## 5. Check it and start it

```sh
(
  set -ex
  sudo -u nucifraga /usr/local/bin/nucifraga check --config /etc/nucifraga/nucifraga.toml
  sudo -u nucifraga /usr/local/bin/nucifraga serve --config /etc/nucifraga/nucifraga.toml
)
```

The first one starts nothing, and says what to correct. The second one is ready when it writes `Nucifraga 0.1.0 is ready at`,
and works until `Ctrl+C`, which stops it in order. From another window, this answers `It answers.`:

```sh
sudo -u nucifraga /usr/local/bin/nucifraga probe --config /etc/nucifraga/nucifraga.toml
```

## 6. Leave it as a service

First stop with `Ctrl+C` the one that you started in the fifth step.

**Linux,** with the file `nucifraga.service` that comes with the program:

```sh
(
  set -ex
  test ! -e /etc/systemd/system/nucifraga.service
  sudo install -m 644 nucifraga-0.1.0/nucifraga.service /etc/systemd/system/nucifraga.service
  sudo systemctl enable --now nucifraga
)
```

Its log, for which `sudo` is needed:

```sh
sudo journalctl -u nucifraga
```

**macOS,** with the file `nucifraga.plist`. It uses the account and the group `_nucifraga`, those of the second step.

```sh
(
  set -ex
  test ! -e /Library/LaunchDaemons/nucifraga.plist
  sudo mkdir -m 750 /usr/local/var/log/nucifraga
  sudo chown _nucifraga:_nucifraga /usr/local/var/log/nucifraga
  sudo install -m 644 nucifraga-0.1.0/nucifraga.plist /Library/LaunchDaemons/nucifraga.plist
  sudo launchctl bootstrap system /Library/LaunchDaemons/nucifraga.plist
)
```

**Windows.** It is not a service of Windows yet: `ornis` starts it, or a task of the Task Scheduler, "At startup" and with the
account of Nucifraga. To stop it in order, use `Ctrl+C` in its window. Ending the task cuts it, and what was confirmed is not
lost.

**Then make the first backup, and rehearse restoring it:** [Back up and restore](backup.md).

## How many files it may open

Each connection takes one, and it attends up to 500 at once. If the system lets it open fewer files, it attends fewer connections
and says so when it starts: "The system lets Nucifraga open few files". The service files above already ask for enough.

| | To see it | To raise it |
|---|---|---|
| Linux, with systemd | `grep "open files" /proc/$(pidof nucifraga)/limits` | `LimitNOFILE=` in `nucifraga.service` |
| Linux and macOS, by hand | `ulimit -n` | `ulimit -n 4096`, in the same window, before starting it |
| macOS, with launchd | `launchctl limit maxfiles` | `NumberOfFiles`, twice, in `nucifraga.plist` |
| A container | `grep "open files" /proc/$(docker inspect --format '{{.State.Pid}}' nucifraga)/limits` | `--ulimit nofile=4096:4096` in `docker run` |
| Windows | It has no limit of this kind | |

## In a container

Its configuration and its keys go in a folder of its own, `/etc/nucifraga-container`, so that it does not touch an installation without
containers that is in the same computer. Inside the container that folder is `/etc/nucifraga`.

The image has only the program: no shell and no system. It runs with the user 65532, which has to be able to read the
configuration and the keys. Its data is in `/var/lib/nucifraga`, which has to be a volume.

**Bring the image.** Download `nucifraga-0.1.0-release.json` and check it as in the first step, with both checks. This shows two pairs of lines from it:

```sh
grep -A 1 image_digest nucifraga-0.1.0-release.json
```

Of the pair whose second line names your processor, `linux-x86-64` or `linux-arm64`, copy what is between quotes after `image_digest`: it
begins with `sha256:`. In this block, put it in place of `image_digest`, between the quotes. Docker refuses any image that is not that one:

```sh
(
  set -ex
  digest='image_digest'
  docker pull "ghcr.io/eribertocz/nucifraga@$digest"
  docker tag "ghcr.io/eribertocz/nucifraga@$digest" ghcr.io/eribertocz/nucifraga:0.1.0
)
```

**In a closed network,** download the file `.oci.tar` of your processor in another computer, check it as in the first step, take it, and
give it to Docker with [`skopeo`](https://github.com/containers/skopeo), in place of the orders above:

```sh
(
  set -ex
  mkdir nucifraga-image-0.1.0
  tar -xf nucifraga-0.1.0-linux-x86-64.oci.tar -C nucifraga-image-0.1.0
  skopeo copy oci:nucifraga-image-0.1.0:0.1.0 docker-daemon:ghcr.io/eribertocz/nucifraga:0.1.0
)
```

`docker load --input` with that file serves only if Docker keeps its images in the storage of containerd. It does if
`docker info --format '{{.DriverStatus}}'` names `io.containerd.snapshotter.v1`; with any other answer, use `skopeo`, which serves for both.

`skopeo` does not look at `DOCKER_HOST`: if you use it, put `--dest-daemon-host "$DOCKER_HOST"` after `copy`. The digest that Docker shows for
an image that `skopeo` brought is not the one of `nucifraga-0.1.0-release.json`: what you checked is the file.

**Prepare its folder and its keys:**

```sh
(
  set -ex
  docker image inspect --format ok ghcr.io/eribertocz/nucifraga:0.1.0
  sudo mkdir -m 700 /etc/nucifraga-container
  sudo chown 65532:65532 /etc/nucifraga-container
  docker run --rm --volume /etc/nucifraga-container:/etc/nucifraga ghcr.io/eribertocz/nucifraga:0.1.0 keys new /etc/nucifraga/keys
  sudo sh -c 'umask 077; set -C; echo later > /etc/nucifraga-container/client.secret'
  sudo chown 65532:65532 /etc/nucifraga-container/client.secret
)
```

Write `/etc/nucifraga-container/nucifraga.toml` with `sudoedit`, with the same content as above. For something outside the container to reach it, it needs a certificate, which the
user 65532 can read, and `listen_address = "0.0.0.0"`.

```sh
(
  set -ex
  docker run --rm --volume /etc/nucifraga-container:/etc/nucifraga:ro ghcr.io/eribertocz/nucifraga:0.1.0 check --config /etc/nucifraga/nucifraga.toml
  docker run --detach --name nucifraga --restart on-failure --read-only --stop-timeout 35 \
    --ulimit nofile=4096:4096 --publish 47403:47403 \
    --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga-container:/etc/nucifraga:ro \
    ghcr.io/eribertocz/nucifraga:0.1.0 serve --config /etc/nucifraga/nucifraga.toml
)
```

In a few seconds, this answers `It answers.`:

```sh
docker exec nucifraga /usr/local/bin/nucifraga probe --config /etc/nucifraga/nucifraga.toml
```
