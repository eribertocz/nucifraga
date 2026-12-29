# Actualizar

Los ejemplos van de la 0.1.0 a una 0.1.1 inventada. **Una configuración que servía para la versión anterior puede no servir para la
nueva.** Antes de actualizar, lea en [la lista de cambios](../../CHANGELOG.md) qué cambió y cómo se escribe ahora.

1. **Haga una copia de seguridad, con el nombre `before-0.1.1`, y verifíquela:** [Copiar y restaurar](backup.md). Es el único camino de
   vuelta.
2. Descargue la versión nueva y compruébela, como en el primer paso de [Instalar](install.md).
3. Pegue el bloque de su sistema. Comprueba que la versión que tiene es la 0.1.0, conserva su programa como `nucifraga-0.1.0`, pone el nuevo,
   revisa con él la configuración, que no inicia nada, inicia, y muestra la versión que queda. **Se detiene en la primera orden que falla:**
   [cómo están escritas las órdenes](README.md).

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

**Windows.** Deténgalo primero con `Ctrl+C` en su ventana, e inícielo después como siempre.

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

**En un contenedor.** Traiga primero la imagen nueva, por su huella, como en [Instalar](install.md#en-un-contenedor): compruebe
`nucifraga-0.1.1-release.json`, busque la huella de su procesador con `grep -A 1 image_digest nucifraga-0.1.1-release.json`, y póngala aquí:

```sh
(
  set -ex
  digest='image_digest'
  docker pull "ghcr.io/eribertocz/nucifraga@$digest"
  docker tag "ghcr.io/eribertocz/nucifraga@$digest" ghcr.io/eribertocz/nucifraga:0.1.1
)
```

En una red cerrada, en lugar de esas órdenes, desempaquete el archivo `.oci.tar` y déselo a Docker:

```sh
(
  set -ex
  mkdir nucifraga-image-0.1.1
  tar -xf nucifraga-0.1.1-linux-x86-64.oci.tar -C nucifraga-image-0.1.1
  skopeo copy oci:nucifraga-image-0.1.1:0.1.1 docker-daemon:ghcr.io/eribertocz/nucifraga:0.1.1
)
```

Después:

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

El primer inicio puede tardar más que los otros: convierte lo que escribió la versión anterior.

## Volver a la versión anterior

Una versión no lee lo que escribió otra más nueva: lo dice, y no toca nada. Por eso volver es poner el programa anterior y restaurar la
copia de seguridad que hizo antes de actualizar. **Lo que se hizo después de esa copia se pierde.**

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

**Windows.** Deténgalo primero con `Ctrl+C` en su ventana, e inícielo después como siempre.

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

**En un contenedor**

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

Cuando lo restaurado es correcto, `restore --keep` libera el espacio de lo que había: [Copiar y restaurar](backup.md).

## Qué versiones se corrigen

Antes de la 1.0, solo la última. [`SECURITY.md`](../../SECURITY.md) dice cuál es.

**Cuando se retira una versión** porque tiene un fallo grave, su página en
[las versiones publicadas](https://github.com/eribertocz/nucifraga/releases) lo dice en su primera línea, con la versión que lo
corrige, y hay un aviso en [los avisos de seguridad](https://github.com/eribertocz/nucifraga/security/advisories). Un archivo
publicado nunca se cambia ni se borra.

**Nucifraga no sale a buscarlo,** porque no se conecta a nada que no esté en su configuración. `ornis` lee los avisos y se lo dice. Sin
`ornis`, suscríbase: en la página del repositorio, **Watch**, **Custom**, **Releases** y **Security alerts**.
