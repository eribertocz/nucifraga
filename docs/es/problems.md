# Cuando algo falla

Cada error dice qué pasó, qué no se hizo y qué hacer ahora. Empiece por ahí. `nucifraga check` revisa la configuración y las claves, y la
última línea del registro dice por qué no se inició.

## El disco está lleno

Nucifraga sigue respondiendo, pero `/readyz` responde 503 y no se escribe nada nuevo. Lo que se confirmó no se pierde.

1. Libere espacio en ese disco, o amplíelo. **No borre nada dentro de la carpeta de los datos.** Lo que `restore` conservó de antes, si lo
   restaurado es correcto, se borra con `restore --keep`: [Copiar y restaurar](backup.md).
2. En unos segundos vuelve a estar listo. Si no, inícielo otra vez.

Si el lleno es el disco de las copias, borre copias antiguas enteras, pero nunca la única que haya verificado.

## Se perdió `storage.key`

**Mientras Nucifraga siga iniciado o sus datos estén ahí, busque la copia** que sacó del equipo al instalarlo, y póngala en su lugar. La
buena es aquella con la que `nucifraga check` y el inicio no dan ningún error.

**Si no hay copia, el contenido se perdió, también el de todas las copias de seguridad.** Nadie puede abrirlo, y nosotros tampoco. Solo
queda empezar de nuevo: guarde aparte los datos anteriores, por si aparece la clave, e instálelo con claves nuevas y una carpeta vacía.

Si alguien más pudo leerla, cámbiela, con Nucifraga detenido:

```sh
(
  set -ex
  sudo /usr/local/bin/nucifraga keys new /etc/nucifraga/new-keys
  sudo chown -R nucifraga:nucifraga /etc/nucifraga/new-keys
  sudo -u nucifraga /usr/local/bin/nucifraga keys change /etc/nucifraga/new-keys/storage.key --config /etc/nucifraga/nucifraga.toml
)
```

Después escriba la ruta nueva en `storage.key` de la configuración, e inicie. Si se corta, la misma orden lo termina. **Conserve la clave
anterior:** las copias hechas con ella todavía la necesitan.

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

El código es `NUC_STO_DAMAGED`, con la ruta de lo que está dañado. Lo dañado queda cerrado, y lo demás funciona.

1. **Deje la carpeta de los datos como está,** y no borre las copias que tenga.
2. Revise el disco: lo que se daña una vez suele volver a dañarse.
3. Busque la última copia que esté bien, con `nucifraga verify-backup`, y restáurela: [Copiar y restaurar](backup.md).
4. Si prefiere conservar lo demás y perder solo lo dañado, haga una copia con `--with-damage`: lo copia todo como está y anota lo dañado.

   ```sh
   sudo -u nucifraga /usr/local/bin/nucifraga backup /mnt/backups/with-damage --with-damage --config /etc/nucifraga/nucifraga.toml
   ```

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
