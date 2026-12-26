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
mkdir unpacked
tar -xzf nucifraga-0.1.0-linux-x86-64.tar.gz -C unpacked
sudo install -m 755 unpacked/nucifraga /usr/local/bin/nucifraga
sudo useradd --system --home-dir /var/lib/nucifraga --shell /usr/sbin/nologin nucifraga
sudo install -d -m 750 -o root -g nucifraga /etc/nucifraga
sudo install -d -m 700 -o nucifraga -g nucifraga /var/lib/nucifraga
```

**macOS.** Sirven las mismas órdenes, con los lugares de su columna, salvo la que crea la cuenta: créela en Ajustes del Sistema, o
use la suya si solo usted usa el equipo. Si macOS dice que no puede comprobar el programa, y usted sí lo comprobó en el primer
paso, esto lo deja iniciar: `sudo xattr -d com.apple.quarantine /usr/local/bin/nucifraga`.

**Windows.** Descomprima el archivo y copie `nucifraga.exe` a su lugar. Las órdenes de esta página son las mismas en PowerShell, sin
`sudo` y con los lugares de su columna.

`nucifraga version` responde `nucifraga 0.1.0`.

## 3. Crear sus claves

```sh
sudo nucifraga keys new /etc/nucifraga/keys
sudo chown -R nucifraga:nucifraga /etc/nucifraga/keys
```

Crea dos archivos:

| Archivo | Para qué sirve | Si se pierde |
|---|---|---|
| `storage.key` | Abre todo lo que se guarda | Se pierde el contenido, también el de las copias de seguridad. Nadie puede recuperarlo |
| `audit.key` | Firmará el registro, desde la 0.2 | Se crea otra |

**Antes del primer inicio, guarde una copia de los dos fuera de este equipo,** y nunca junto a las copias de seguridad: una copia sin
`storage.key` no sirve, y quien tiene las dos cosas puede leerlo todo. En Windows, compruebe que solo la cuenta de Nucifraga puede
abrir su carpeta.

## 4. Escribir su configuración

En `/etc/nucifraga/nucifraga.toml`:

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
echo "later" | sudo install -m 600 -o nucifraga -g nucifraga /dev/stdin /etc/nucifraga/client.secret
```

En Windows, escriba cada ruta entre comillas simples: `'C:\ProgramData\Nucifraga\data'`. Todas las claves están en
[la referencia](../../spec/reference/configuration.md), en inglés.

**Para que otros equipos lleguen a él,** necesita un certificado. Sin uno solo escucha en el propio equipo:

```toml
[server]
address = "https://nucifraga.example.com"
listen_address = "0.0.0.0"
listen_port = 443
tls_certificate = "/etc/nucifraga/tls.crt"
tls_key = "/etc/nucifraga/tls.key"
```

En Linux, solo el administrador puede escuchar en un puerto menor que 1024: use otro, como 47403, o póngalo detrás del proxy de su
empresa. Cuando se renueve el certificado, reemplace sus archivos: se usa en un minuto, sin detener nada.

## 5. Revisarlo e iniciarlo

```sh
sudo -u nucifraga nucifraga check --config /etc/nucifraga/nucifraga.toml
sudo -u nucifraga nucifraga serve --config /etc/nucifraga/nucifraga.toml
```

La primera no inicia nada, y dice qué corregir. La segunda está lista cuando escribe `Nucifraga 0.1.0 está listo en`, y funciona
hasta `Ctrl+C`, que la detiene en orden. Desde otra ventana, esto responde `Responde.`:

```sh
sudo -u nucifraga nucifraga probe --config /etc/nucifraga/nucifraga.toml
```

## 6. Dejarlo como servicio

**Linux,** con el archivo `nucifraga.service` que viene con el programa:

```sh
sudo install -m 644 unpacked/nucifraga.service /etc/systemd/system/nucifraga.service
sudo systemctl enable --now nucifraga
journalctl -u nucifraga
```

**macOS,** con el archivo `nucifraga.plist`. Usa la cuenta `_nucifraga`: escriba la suya en él si no creó esa.

```sh
sudo install -d -o _nucifraga /usr/local/var/log/nucifraga
sudo install -m 644 unpacked/nucifraga.plist /Library/LaunchDaemons/nucifraga.plist
sudo launchctl bootstrap system /Library/LaunchDaemons/nucifraga.plist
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

La imagen solo tiene el programa: ni intérprete de órdenes ni sistema. Funciona con el usuario 65532, que tiene que poder leer la
configuración y las claves. Sus datos están en `/var/lib/nucifraga`, que tiene que ser un volumen.

Descargue el archivo `.oci.tar` de su procesador, compruébelo como en el primer paso, y:

```sh
docker load --input nucifraga-0.1.0-linux-x86-64.oci.tar
image=ghcr.io/eribertocz/nucifraga:0.1.0

sudo install -d -o 65532 -g 65532 /etc/nucifraga
docker run --rm --volume /etc/nucifraga:/etc/nucifraga $image keys new /etc/nucifraga/keys
echo "later" | sudo install -m 600 -o 65532 -g 65532 /dev/stdin /etc/nucifraga/client.secret
```

`docker pull ghcr.io/eribertocz/nucifraga:0.1.0` trae la misma imagen del registro, en lugar de la primera orden.

Escriba `/etc/nucifraga/nucifraga.toml` como arriba. Para que llegue a él algo de fuera del contenedor, necesita un certificado y
`listen_address = "0.0.0.0"`.

```sh
docker run --rm --volume /etc/nucifraga:/etc/nucifraga:ro $image check --config /etc/nucifraga/nucifraga.toml
docker run --detach --name nucifraga --restart on-failure --read-only --stop-timeout 35 \
  --ulimit nofile=4096:4096 --publish 47403:47403 \
  --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga:/etc/nucifraga:ro \
  $image serve --config /etc/nucifraga/nucifraga.toml
docker exec nucifraga /usr/local/bin/nucifraga probe --config /etc/nucifraga/nucifraga.toml
```
