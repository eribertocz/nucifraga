# Actualizar

Los ejemplos van de la 0.1.0 a una 0.1.1 inventada. Una configuración que servía para la versión anterior sigue sirviendo.

1. **Haga una copia de seguridad, con el nombre `before-0.1.1`, y verifíquela:** [Copiar y restaurar](backup.md). Es el único camino de
   vuelta.
2. Descargue la versión nueva y compruébela, como en el primer paso de [Instalar](install.md).
3. Detenga Nucifraga, conserve el programa que tiene, ponga el nuevo, revise con él la configuración, que no inicia nada, e inicie:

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

**Windows.** Deténgalo primero con `Ctrl+C` en su ventana, e inícielo después como siempre.

```powershell
Expand-Archive nucifraga-0.1.1-windows-x86-64.zip new
Copy-Item 'C:\Program Files\Nucifraga\nucifraga.exe' 'C:\Program Files\Nucifraga\nucifraga-previous.exe'
Copy-Item new\nucifraga.exe 'C:\Program Files\Nucifraga\nucifraga.exe'
& 'C:\Program Files\Nucifraga\nucifraga.exe' check --config 'C:\ProgramData\Nucifraga\nucifraga.toml'
```

**En un contenedor**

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

El primer inicio puede tardar más que los otros: convierte lo que escribió la versión anterior.

## Volver a la versión anterior

Una versión no lee lo que escribió otra más nueva: lo dice, y no toca nada. Por eso volver es poner el programa anterior y restaurar la
copia de seguridad que hizo antes de actualizar. **Lo que se hizo después de esa copia se pierde.**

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

**Windows.** Deténgalo primero con `Ctrl+C` en su ventana, e inícielo después como siempre.

```powershell
Copy-Item 'C:\Program Files\Nucifraga\nucifraga-previous.exe' 'C:\Program Files\Nucifraga\nucifraga.exe'
& 'C:\Program Files\Nucifraga\nucifraga.exe' restore 'D:\backups\before-0.1.1' --config 'C:\ProgramData\Nucifraga\nucifraga.toml'
```

**En un contenedor**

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

Cuando lo restaurado es correcto, `restore --keep` libera el espacio de lo que había: [Copiar y restaurar](backup.md).

## Qué versiones se corrigen

Antes de la 1.0, solo la última. [`SECURITY.md`](../../SECURITY.md) dice cuál es.

**Cuando se retira una versión** porque tiene un fallo grave, su página en
[las versiones publicadas](https://github.com/eribertocz/nucifraga/releases) lo dice en su primera línea, con la versión que lo
corrige, y hay un aviso en [los avisos de seguridad](https://github.com/eribertocz/nucifraga/security/advisories). Un archivo
publicado nunca se cambia ni se borra.

**Nucifraga no sale a buscarlo,** porque no se conecta a nada que no esté en su configuración. `ornis` lee los avisos y se lo dice. Sin
`ornis`, suscríbase: en la página del repositorio, **Watch**, **Custom**, **Releases** y **Security alerts**.
