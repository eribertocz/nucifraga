# Instalar

Necesita un equipo con uno de estos sistemas, y nada más: ni Python, ni Node, ni una base de datos.

| Sistema | Archivo |
|---|---|
| Linux, x86 de 64 bits | `nucifraga-0.1.0-linux-x86-64.tar.gz` |
| Linux, ARM de 64 bits | `nucifraga-0.1.0-linux-arm64.tar.gz` |
| macOS 14 o posterior, Apple silicon | `nucifraga-0.1.0-macos-arm64.tar.gz` |
| macOS 14 o posterior, Intel | `nucifraga-0.1.0-macos-x86-64.tar.gz` |
| Windows 11 o Windows Server 2022 | `nucifraga-0.1.0-windows-x86-64.zip` |
| Contenedores | [Aparte, más abajo](#en-un-contenedor) |

Sus datos necesitan un disco del propio equipo, con ext4, XFS, APFS o NTFS. Un disco de red no sirve para los datos, y sí para las
copias de seguridad.

En Linux el programa lleva dentro todo lo que necesita, para funcionar en cualquier distribución y en una imagen sin nada más. Eso
tiene un costo: con 10.000 archivos pequeños, una copia de seguridad tardó de 2,3 a 2,6 segundos, y de 1,6 a 1,9 una compilación que
usa la biblioteca del sistema. Mientras solo responde, nadie lo nota.

**Cada bloque se detiene en la primera orden que falla, y no reemplaza nada de lo que haya:** [cómo están escritas las órdenes](README.md).

## 1. Descargarlo y comprobarlo

De [las versiones publicadas](https://github.com/eribertocz/nucifraga/releases), descargue el archivo de su sistema, el que tiene
el mismo nombre y termina en `.sigstore.json`, y `nucifraga-0.1.0-sha256sums.txt`. Póngalos en la misma carpeta.

**Que llegó entero.** El número tiene que ser el de su línea en `nucifraga-0.1.0-sha256sums.txt`:

| Sistema | Orden |
|---|---|
| Linux | `sha256sum nucifraga-0.1.0-linux-x86-64.tar.gz` |
| macOS | `shasum -a 256 nucifraga-0.1.0-macos-arm64.tar.gz` |
| Windows, en PowerShell | `Get-FileHash nucifraga-0.1.0-windows-x86-64.zip` |

**Que es nuestro.** Con el [cliente de GitHub](https://cli.github.com), en cualquier sistema:

```sh
gh attestation verify nucifraga-0.1.0-linux-x86-64.tar.gz \
  --bundle nucifraga-0.1.0-linux-x86-64.tar.gz.sigstore.json \
  --repo eribertocz/nucifraga \
  --signer-workflow eribertocz/nucifraga/.github/workflows/release.yml \
  --source-ref refs/tags/v0.1.0
```

Si falla cualquiera de las dos cosas, no lo instale.

## 2. Ponerlo en su lugar

| | Linux | macOS | Windows |
|---|---|---|---|
| El programa | `/usr/local/bin/nucifraga` | `/usr/local/bin/nucifraga` | `C:\Program Files\Nucifraga\nucifraga.exe` |
| La configuración y las claves | `/etc/nucifraga` | `/usr/local/etc/nucifraga` | `C:\ProgramData\Nucifraga` |
| Los datos | `/var/lib/nucifraga` | `/usr/local/var/lib/nucifraga` | `C:\ProgramData\Nucifraga\data` |

Pueden ser otros: la configuración dice dónde están los datos y las claves. El resto de esta página usa los de Linux.

**Linux.** Funciona con una cuenta propia, que no puede hacer nada más:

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

**macOS.** Lo mismo, con una cuenta que empieza por `_`, como las del sistema. Se detiene si alguien ya tiene ese nombre o
el número 390: entonces use otro número menor que 500, en todos los lugares. En Intel, el archivo es el de `macos-x86-64`.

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

Si macOS dice que no puede comprobar el programa, y usted sí lo comprobó en el primer paso, esto lo deja iniciar:
`sudo xattr -d com.apple.quarantine /usr/local/bin/nucifraga`.

**En el resto de la guía, en macOS,** escriba `_nucifraga` donde las órdenes dicen `-o nucifraga`, `-g nucifraga`, `-u nucifraga` o
`nucifraga:nucifraga`, y los lugares de su columna.

**Windows.** En PowerShell como administrador, con la cuenta que lo usará. `icacls` deja la carpeta de las claves y de los
datos solo para esa cuenta y los administradores:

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

Esto le da al programa su nombre corto, solo en esa ventana:

```powershell
Set-Alias nucifraga 'C:\Program Files\Nucifraga\nucifraga.exe'
```

**En el resto de la guía, en Windows,** las órdenes son las mismas sin `sudo -u nucifraga` ni `sudo`, con los lugares de su columna. Las que
empiezan por `install`, `mkdir` o `chown` no hacen falta, ni `set -ex`.

`nucifraga version` responde `nucifraga 0.1.0`.

## 3. Crear sus claves

```sh
(
  set -ex
  sudo /usr/local/bin/nucifraga keys new /etc/nucifraga/keys
  sudo chown -R nucifraga:nucifraga /etc/nucifraga/keys
)
```

Crea dos archivos:

| Archivo | Para qué sirve | Si se pierde |
|---|---|---|
| `storage.key` | Abre todo lo que se guarda | Se pierde el contenido, también el de las copias de seguridad. Nadie puede recuperarlo |
| `audit.key` | Firmará el registro, desde la 0.2 | Se crea otra |

**Antes del primer inicio, guarde una copia de los dos fuera de este equipo,** y nunca junto a las copias de seguridad: una copia sin
`storage.key` no sirve, y quien tiene las dos cosas puede leerlo todo. Solo el administrador y la cuenta de Nucifraga pueden leerlas. Esto
le deja a usted una copia en la carpeta `nucifraga-keys`:

```sh
(
  set -ex
  mkdir -m 700 nucifraga-keys
  sudo cp /etc/nucifraga/keys/storage.key /etc/nucifraga/keys/audit.key nucifraga-keys
  sudo chown -R "$(id -u):$(id -g)" nucifraga-keys
)
```

Lleve esa carpeta a otro equipo o a una memoria USB, y bórrela de este: `rm -r nucifraga-keys`.

En Windows, copie la carpeta `C:\ProgramData\Nucifraga\keys`, y compruebe que solo la cuenta de Nucifraga puede abrirla.

## 4. Escribir su configuración

Solo el administrador escribe en esa carpeta. `sudoedit /etc/nucifraga/nucifraga.toml` abre el archivo, que tiene que decir:

```toml
language = "es"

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

La última parte es el proveedor de identidad de su empresa. Hay que escribirla, aunque esta versión no se conecta a él: empieza a
usarse en la 0.3. Si todavía no lo tiene, deje esos valores y escriba cualquier cosa en el archivo del secreto:

```sh
(
  set -ex
  sudo sh -c 'umask 077; set -C; echo later > /etc/nucifraga/client.secret'
  sudo chown nucifraga:nucifraga /etc/nucifraga/client.secret
)
```

En Windows, `New-Item 'C:\ProgramData\Nucifraga\client.secret' -Value later`, y escriba cada ruta entre comillas simples: `'C:\ProgramData\Nucifraga\data'`. Todas las claves están en
[la referencia](../../spec/reference/configuration.md), en inglés.

**Para que otros equipos lleguen a él,** necesita un certificado. Sin uno solo escucha en el propio equipo. **Esto va en lugar del
`[server]` que hay en el archivo:** con dos, no es válido.

```toml
[server]
address = "https://nucifraga.example.com:47403"
listen_address = "0.0.0.0"
listen_port = 47403
tls_certificate = "/etc/nucifraga/tls.crt"
tls_key = "/etc/nucifraga/tls.key"
```

Copie el certificado y su clave a esas dos rutas, con `sudo cp`. Después déjelos a la cuenta de Nucifraga, que tiene que poder leerlos:

```sh
(
  set -ex
  sudo chown nucifraga:nucifraga /etc/nucifraga/tls.crt /etc/nucifraga/tls.key
  sudo chmod 600 /etc/nucifraga/tls.crt /etc/nucifraga/tls.key
)
```

En Linux, solo el administrador puede escuchar en un puerto menor que 1024, como el 443. Si las personas tienen que llegar a él sin
escribir un puerto, póngalo detrás del proxy de su empresa. Cuando se renueve el certificado, copie los archivos nuevos encima de esos,
también con `sudo cp`: se usa en un minuto, sin detener nada.

## 5. Revisarlo e iniciarlo

```sh
(
  set -ex
  sudo -u nucifraga /usr/local/bin/nucifraga check --config /etc/nucifraga/nucifraga.toml
  sudo -u nucifraga /usr/local/bin/nucifraga serve --config /etc/nucifraga/nucifraga.toml
)
```

La primera no inicia nada, y dice qué corregir. La segunda está lista cuando escribe `Nucifraga 0.1.0 está listo en`, y funciona
hasta `Ctrl+C`, que la detiene en orden. Desde otra ventana, esto responde `Responde.`:

```sh
sudo -u nucifraga /usr/local/bin/nucifraga probe --config /etc/nucifraga/nucifraga.toml
```

## 6. Dejarlo como servicio

Detenga antes con `Ctrl+C` el que inició en el quinto paso.

**Linux,** con el archivo `nucifraga.service` que viene con el programa:

```sh
(
  set -ex
  test ! -e /etc/systemd/system/nucifraga.service
  sudo install -m 644 nucifraga-0.1.0/nucifraga.service /etc/systemd/system/nucifraga.service
  sudo systemctl enable --now nucifraga
)
```

Su registro, para el que hace falta `sudo`:

```sh
sudo journalctl -u nucifraga
```

**macOS,** con el archivo `nucifraga.plist`. Usa la cuenta y el grupo `_nucifraga`, los del segundo paso.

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

**Windows.** Todavía no es un servicio de Windows: lo inicia `ornis`, o una tarea del Programador de tareas, "Al iniciar el sistema" y
con la cuenta de Nucifraga. Para detenerlo en orden, use `Ctrl+C` en su ventana. Terminar la tarea lo corta, y lo que se confirmó
no se pierde.

**Después haga la primera copia de seguridad, y ensaye restaurarla:** [Copiar y restaurar](backup.md).

## Cuántos archivos puede abrir

Cada conexión ocupa uno, y atiende hasta 500 a la vez. Si el sistema le deja abrir menos archivos, atiende menos conexiones y lo dice
al iniciar: "El sistema deja que Nucifraga abra pocos archivos". Los archivos de servicio de arriba ya piden los necesarios.

| | Para verlo | Para subirlo |
|---|---|---|
| Linux, con systemd | `grep "open files" /proc/$(pidof nucifraga)/limits` | `LimitNOFILE=` en `nucifraga.service` |
| Linux y macOS, a mano | `ulimit -n` | `ulimit -n 4096`, en la misma ventana, antes de iniciarlo |
| macOS, con launchd | `launchctl limit maxfiles` | `NumberOfFiles`, dos veces, en `nucifraga.plist` |
| Un contenedor | `grep "open files" /proc/$(docker inspect --format '{{.State.Pid}}' nucifraga)/limits` | `--ulimit nofile=4096:4096` en `docker run` |
| Windows | No tiene un límite de este tipo | |

## En un contenedor

Su configuración y sus claves van en una carpeta propia, `/etc/nucifraga-container`, para no tocar una instalación sin contenedores que haya
en el mismo equipo. Dentro del contenedor esa carpeta es `/etc/nucifraga`.

La imagen solo tiene el programa: ni intérprete de órdenes ni sistema. Funciona con el usuario 65532, que tiene que poder leer la
configuración y las claves. Sus datos están en `/var/lib/nucifraga`, que tiene que ser un volumen.

**Traiga la imagen.** Descargue `nucifraga-0.1.0-release.json` y compruébelo como en el primer paso, con las dos comprobaciones. Esto muestra dos pares de líneas de él:

```sh
grep -A 1 image_digest nucifraga-0.1.0-release.json
```

Del par cuya segunda línea nombra su procesador, `linux-x86-64` o `linux-arm64`, copie lo que está entre comillas después de `image_digest`:
empieza por `sha256:`. En este bloque, póngalo en lugar de `image_digest`, entre las comillas. Docker rechaza cualquier imagen que no sea esa:

```sh
(
  set -ex
  digest='image_digest'
  docker pull "ghcr.io/eribertocz/nucifraga@$digest"
  docker tag "ghcr.io/eribertocz/nucifraga@$digest" ghcr.io/eribertocz/nucifraga:0.1.0
)
```

**En una red cerrada,** descargue en otro equipo el archivo `.oci.tar` de su procesador, compruébelo como en el primer paso, llévelo, y
déselo a Docker con [`skopeo`](https://github.com/containers/skopeo), en lugar de las órdenes de arriba:

```sh
(
  set -ex
  mkdir nucifraga-image-0.1.0
  tar -xf nucifraga-0.1.0-linux-x86-64.oci.tar -C nucifraga-image-0.1.0
  skopeo copy oci:nucifraga-image-0.1.0:0.1.0 docker-daemon:ghcr.io/eribertocz/nucifraga:0.1.0
)
```

`docker load --input` con ese archivo solo sirve si Docker guarda sus imágenes en el almacén de containerd. Es así si
`docker info --format '{{.DriverStatus}}'` nombra `io.containerd.snapshotter.v1`; con cualquier otra respuesta, use `skopeo`, que sirve para los dos.

`skopeo` no mira `DOCKER_HOST`: si usted lo usa, ponga `--dest-daemon-host "$DOCKER_HOST"` después de `copy`. La huella (`digest`) que Docker
muestra de una imagen que trajo `skopeo` no es la de `nucifraga-0.1.0-release.json`: lo que usted comprobó es el archivo.

**Prepare su carpeta y sus claves:**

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

Escriba `/etc/nucifraga-container/nucifraga.toml` con `sudoedit`, con el mismo contenido de arriba. Para que llegue a él algo de fuera del contenedor, necesita un certificado, que
el usuario 65532 pueda leer, y `listen_address = "0.0.0.0"`.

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

En unos segundos, esto responde `Responde.`:

```sh
docker exec nucifraga /usr/local/bin/nucifraga probe --config /etc/nucifraga/nucifraga.toml
```
