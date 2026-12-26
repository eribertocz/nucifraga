# Actualizar

1. **Haga una copia de seguridad y verifíquela:** [Copiar y restaurar](backup.md). Es el único camino de vuelta.
2. Descargue la versión nueva, y compruébela como en [Instalar](install.md).
3. Detenga Nucifraga, reemplace el programa, y revise la configuración con el nuevo, que no inicia nada:

   ```sh
   sudo systemctl stop nucifraga
   sudo install -m 755 unpacked/nucifraga /usr/local/bin/nucifraga
   sudo -u nucifraga nucifraga check --config /etc/nucifraga/nucifraga.toml
   sudo systemctl start nucifraga
   ```

Una configuración que servía para la versión anterior sigue sirviendo.

## Volver a la versión anterior

Una versión no lee lo que escribió otra más nueva: lo dice, y no toca nada. Para volver, ponga el programa anterior en su lugar y
restaure la copia de seguridad que hizo antes de actualizar, como dice [Copiar y restaurar](backup.md). **Lo que se hizo después de
esa copia se pierde.**

## Qué versiones se corrigen

Antes de la 1.0, solo la última. [`SECURITY.md`](../../SECURITY.md) dice cuál es.

**Cuando se retira una versión** porque tiene un fallo grave, su página en
[las versiones publicadas](https://github.com/eribertocz/nucifraga/releases) lo dice en su primera línea, con la versión que lo
corrige, y hay un aviso en [los avisos de seguridad](https://github.com/eribertocz/nucifraga/security/advisories). Un archivo
publicado nunca se cambia ni se borra.

**Nucifraga no sale a buscarlo,** porque no se conecta a nada que no esté en su configuración. `ornis` lee los avisos y se lo dice. Sin
`ornis`, suscríbase: en la página del repositorio, **Watch**, **Custom**, **Releases** y **Security alerts**.
