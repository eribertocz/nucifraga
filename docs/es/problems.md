# Cuando algo falla

Cada error dice qué pasó, qué no se hizo y qué hacer ahora. Empiece por ahí. `nucifraga check` revisa la configuración y las claves, y
dice el archivo, la línea y qué escribir ahí. La última línea del registro dice por qué no se inició.

## El disco está lleno

Nucifraga sigue respondiendo, pero `/readyz` responde 503 y no se escribe nada nuevo. Lo que se confirmó no se pierde.

1. Libere espacio en ese disco, o amplíelo. **No borre nada dentro de la carpeta de los datos.** Lo que `restore` conservó de antes, si lo
   restaurado es correcto, se borra con `restore --keep`: [Copiar y restaurar](backup.md).
2. En unos segundos vuelve a estar listo. Si no, inícielo otra vez.

Si el lleno es el disco de las copias, borre copias antiguas enteras, pero nunca la única que haya verificado.

## Se perdió `storage.key`

**Mientras Nucifraga siga iniciado o sus datos estén ahí, busque la copia** que sacó del equipo al instalarlo, y póngala en su lugar. La
buena es aquella con la que Nucifraga se inicia: `nucifraga check` no lo prueba.

**Si no hay copia, el contenido se perdió, también el de todas las copias de seguridad.** Nadie puede abrirlo, y nosotros tampoco. Solo
queda empezar de nuevo: guarde aparte los datos anteriores, por si aparece la clave, e instálelo con claves nuevas y una carpeta vacía.

## Cambiar `storage.key`

Si alguien más pudo leerla, cámbiela, con Nucifraga detenido:

```sh
(
  set -ex
  sudo /usr/local/bin/nucifraga keys new /etc/nucifraga/new-keys
  sudo chown -R nucifraga:nucifraga /etc/nucifraga/new-keys
  sudo -u nucifraga /usr/local/bin/nucifraga keys change /etc/nucifraga/new-keys/storage.key --config /etc/nucifraga/nucifraga.toml
)
```

Si `keys change` se corta, la misma orden lo termina. Después:

1. **Antes de iniciar, copie la `storage.key` nueva fuera de este equipo.** Sin ella nadie puede abrir los datos. Esto le deja a usted una copia
   en la carpeta `nucifraga-new-key`: llévesela, y bórrela de aquí. En Windows, copie el archivo a mano.

   ```sh
   (
     set -ex
     mkdir -m 700 nucifraga-new-key
     sudo cp /etc/nucifraga/new-keys/storage.key nucifraga-new-key
     sudo chown -R "$(id -u):$(id -g)" nucifraga-new-key
   )
   ```

2. En la configuración, escriba `/etc/nucifraga/new-keys/storage.key` en `key` de `[storage]`. Deje en `[audit]` la `audit.key` que tenía: la
   nueva no se usa.
3. Inicie, y haga una copia de seguridad.

**Conserve la clave anterior:** las copias hechas con ella todavía la necesitan.

**Para cambiarla otra vez,** use otros nombres en lugar de `new-keys` y `nucifraga-new-key`, como `new-keys-2` y `nucifraga-new-key-2`.

## Una copia de antes de un cambio de clave

Al ensayarla o restaurarla dice `NUC_STO_KEY`, porque solo se abre con la clave de entonces. Haga una segunda configuración para ella:

```sh
sudo sh -c 'umask 022; set -C; cat /etc/nucifraga/nucifraga.toml > /etc/nucifraga/before-change.toml'
```

Ábrala con `sudoedit /etc/nucifraga/before-change.toml`, y escriba en `key` de `[storage]` la ruta de la clave de entonces. La de la
instalación es `/etc/nucifraga/keys/storage.key`. En Windows, copie el archivo a mano. La configuración de siempre queda como está.

Para ensayar:

```sh
(
  set -ex
  sudo -u nucifraga /usr/local/bin/nucifraga restore /mnt/backups/2027-01-15 --to /var/tmp/rehearsal --config /etc/nucifraga/before-change.toml
  sudo rm -r /var/tmp/rehearsal
)
```

Para restaurar. `keys change` pasa lo restaurado a la clave de ahora: nombre la que está en su configuración de siempre.

```sh
(
  set -ex
  sudo systemctl stop nucifraga
  sudo -u nucifraga /usr/local/bin/nucifraga restore /mnt/backups/2027-01-15 --config /etc/nucifraga/before-change.toml
  sudo -u nucifraga /usr/local/bin/nucifraga keys change /etc/nucifraga/new-keys/storage.key --config /etc/nucifraga/before-change.toml
  sudo systemctl start nucifraga
)
```

La pantalla dice que cambie la configuración: aquí no hace falta, porque la de siempre ya nombra esa clave.

`--keep` y `--undo` van con la configuración de siempre, y no con la que nombra la pantalla de `restore`. Con Nucifraga detenido, esto devuelve
lo que había antes:

```sh
sudo -u nucifraga /usr/local/bin/nucifraga restore --undo --config /etc/nucifraga/nucifraga.toml
```

## Hay algo en un lugar que una restauración necesita

El código también es `NUC_STO_DAMAGED`, pero el texto empieza con esas palabras, y la ruta es `replaced`. Saque de la carpeta de los
datos lo que tiene ese nombre. Eso solo no pide restaurar, y hasta entonces `restore` no funciona ahí.

## Una restauración quedó a medias, y hay algo que no espera

El código también es `NUC_STO_DAMAGED`. En la carpeta de los datos hay algo que la restauración no puso, muchas veces porque lo dejó el
explorador de archivos del sistema. Mueva lo que nombra la ruta fuera de la carpeta de los datos, sin borrarlo: en cualquier otro lugar
dentro de ella, la restauración puede borrarlo. Después inicie Nucifraga o repita la orden, que termina la restauración. Si entonces se
nombra otra cosa, muévala también. Si falla por otro motivo, restaure la última copia de seguridad que pase la verificación en una
carpeta vacía, con `--to`, y ponga esa carpeta en `storage.path`.

Si era una restauración con `--to`, la ruta está dentro de ese directorio: sáquelo de ahí. Solo la termina la misma orden, repetida.

## Los datos están dañados

El código es `NUC_STO_DAMAGED`, y Nucifraga no se inicia: esta versión solo guarda aquello sin lo que nada funciona. Si dice que la carpeta
tiene algo que no es de Nucifraga, o que le falta su primer archivo, compruebe antes que `storage.path` es la carpeta correcta.

1. **Deje la carpeta de los datos como está,** y no borre las copias que tenga.
2. Revise el disco: lo que se daña una vez suele volver a dañarse.
3. Busque la última copia que esté bien, con `nucifraga verify-backup`, y restáurela: [Copiar y restaurar](backup.md).

## Una copia está dañada

`nucifraga verify-backup` lo dice, y `restore` no la usa ni toca nada. Use otra. Si la trajo de otro lugar, tráigala de nuevo: la original
puede estar bien.

## Los códigos con los que termina cada orden

| Código | Significado |
|---|---|
| 0 | Hecho, o sano |
| 1 | No se pudo hacer; el motivo está en la pantalla |
| 2 | La orden está mal escrita |
| 3 | La configuración o una clave está mal |
| 4 | No se puede llegar a los datos, están en uso o son de una versión más nueva |
| 5 | Una verificación encontró un daño o una diferencia |

Con `--json`, cualquier orden menos `serve` responde en una forma para programas.
