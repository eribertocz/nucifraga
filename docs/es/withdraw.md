# Retirarlo

En este orden. Los demás módulos de la plataforma siguen igual, porque ninguno necesita a Nucifraga.

**1. Haga la última copia de seguridad y verifíquela,** si algún día puede querer algo de él: [Copiar y restaurar](backup.md). Guárdela
aparte de `storage.key`, y guarde las dos: una no sirve sin la otra.

**2. Deténgalo.**

| Linux | macOS | Contenedor |
|---|---|---|
| `sudo systemctl disable --now nucifraga` | `sudo launchctl bootout system/nucifraga` | `docker stop nucifraga` y después `docker rm nucifraga` |

En Windows, `Ctrl+C` en su ventana, y borre su tarea del Programador de tareas si creó una.

**3. Borre el programa, sus datos y sus claves.** Si lo instaló en otros lugares, `storage.path`, `storage.key` y `audit.signing_key` de
la configuración dicen cuáles. **Sin `storage.key` nadie podrá volver a abrir los datos ni sus copias.**

| | Linux | macOS | Windows |
|---|---|---|---|
| El programa | `/usr/local/bin/nucifraga` | `/usr/local/bin/nucifraga` | `C:\Program Files\Nucifraga` |
| Su servicio | `/etc/systemd/system/nucifraga.service` | `/Library/LaunchDaemons/nucifraga.plist` | |
| Sus datos | `/var/lib/nucifraga` | `/usr/local/var/lib/nucifraga` | `C:\ProgramData\Nucifraga\data` |
| Sus claves y su configuración | `/etc/nucifraga` | `/usr/local/etc/nucifraga` | `C:\ProgramData\Nucifraga` |
| Su registro | en el diario del sistema | `/usr/local/var/log/nucifraga` | |

En Linux:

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

En macOS:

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

En Windows, en PowerShell como administrador:

```powershell
Remove-Item -Recurse 'C:\Program Files\Nucifraga', 'C:\ProgramData\Nucifraga'
```

Si lo copiaba cada noche, borre también `/etc/cron.d/nucifraga`.

En un contenedor, `docker volume rm nucifraga` borra los datos, `docker rmi ghcr.io/eribertocz/nucifraga:0.1.0` el programa, y las claves
y la configuración están en `/etc/nucifraga-container`.

Lo que descargó y desempaquetó sigue donde lo dejó, como la carpeta `nucifraga-0.1.0`: bórrelo a mano.

**4. Borre también las copias de seguridad,** donde las dejara, y las copias de las claves que sacó de este equipo, si no quiere conservar
nada.

Esta versión no deja nada en ningún otro sitio: no se conecta a ningún proveedor ni a otro módulo.
