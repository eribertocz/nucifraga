# Copiar y restaurar

**Haga una copia de seguridad cada día,** en otro disco o en otro equipo: lo que se pierde con un disco es lo que se hizo después de la
última.

Las órdenes de esta página están escritas para Linux. En un contenedor son las [del final](#en-un-contenedor).

## Hacer una copia

Con Nucifraga iniciado o detenido:

```sh
sudo install -d -o nucifraga -g nucifraga /mnt/backups
sudo -u nucifraga nucifraga backup /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
sudo -u nucifraga nucifraga verify-backup /mnt/backups/2027-01-15
```

La primera orden es solo para la primera vez: la cuenta de Nucifraga tiene que poder escribir en la carpeta que contiene las copias, que
puede estar en un disco de red. La de cada copia tiene que estar vacía o no existir, y solo esa cuenta puede leerla.

- **La copia está cifrada, y no lleva `storage.key`.** Guarde esa clave aparte: sin ella no sirve ninguna copia.
- **Si algo estaba dañado,** dice qué, no hace la copia, y dice cómo seguir: [Cuando algo falla](problems.md).

Para hacerla cada noche, en el archivo `/etc/cron.d/nucifraga`:

```
15 1 * * * nucifraga /usr/local/bin/nucifraga backup /mnt/backups/$(date +\%F) --config /etc/nucifraga/nucifraga.toml
```

Nucifraga no borra las copias antiguas. Bórrelas usted, carpetas enteras, y nunca la única que haya verificado.

## Ensayar una restauración

Una copia que nadie restauró es solo una esperanza. Esto la restaura aparte, y no toca nada de lo que está en uso, ni siquiera con
Nucifraga iniciado. También prueba que su `storage.key` la abre:

```sh
sudo -u nucifraga nucifraga restore /mnt/backups/2027-01-15 --to /var/tmp/rehearsal --config /etc/nucifraga/nucifraga.toml
sudo rm -r /var/tmp/rehearsal
```

## Restaurar

**Lo que se hizo después de la copia se pierde.** Verifíquela primero, y detenga Nucifraga:

```sh
sudo systemctl stop nucifraga
sudo -u nucifraga nucifraga restore /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
sudo systemctl start nucifraga
```

Lo que había antes se conserva, y ocupa espacio, hasta que usted decida. Con Nucifraga detenido:

| Si | Orden |
|---|---|
| Lo restaurado es correcto: esto borra lo que había antes | `sudo -u nucifraga nucifraga restore --keep --config /etc/nucifraga/nucifraga.toml` |
| No es la correcta: esto devuelve lo que había antes | `sudo -u nucifraga nucifraga restore --undo --config /etc/nucifraga/nucifraga.toml` |

Si se corta a la mitad, incluso por un corte de luz, inicie Nucifraga, que la termina, o repita la misma orden. No borre nada a mano en
la carpeta de los datos.

## Restaurar en otro equipo

Solo necesita la copia y la `storage.key` con la que se hizo. Puede tener otro sistema.

1. Instale la misma versión, hasta su segundo paso: [Instalar](install.md).
2. Cree claves nuevas, y ponga la `storage.key` anterior en el lugar de la nueva:

   ```sh
   sudo nucifraga keys new /etc/nucifraga/keys
   sudo cp storage.key /etc/nucifraga/keys/storage.key
   sudo chown -R nucifraga:nucifraga /etc/nucifraga/keys
   ```

   La `audit.key` nueva sirve: la anterior no hace falta.
3. Escriba la configuración, como en el cuarto paso.
4. Lleve la copia a este equipo, désela a la cuenta de Nucifraga, restáurela, e inicie:

   ```sh
   sudo chown -R nucifraga:nucifraga /mnt/backups/2027-01-15
   sudo -u nucifraga nucifraga restore /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
   sudo -u nucifraga nucifraga serve --config /etc/nucifraga/nucifraga.toml
   ```

## Cuánto tarda

Depende del disco, porque Nucifraga espera a que cada archivo quede escrito con seguridad. Lo que cuenta es cuánto tarda su disco en
hacer eso con un archivo pequeño, y no cuántos megabytes escribe en un segundo.

| Disco | Un archivo pequeño | 1.000.000 de archivos, 8,4 GB: copia | Verificar | Restaurar |
|---|---|---|---|---|
| Disco virtual de un servidor Linux, ext4 | 0,17 ms | 7 minutos | 4 minutos | 8 minutos |
| macOS en Intel, una máquina de nuestras pruebas | 2,0 ms | 46 minutos, estimado | sin medir | sin medir |
| Windows, un disco virtual de nuestras pruebas | 3,6 ms | 108 minutos, estimado | sin medir | 114 minutos, estimado |

La primera fila se midió con esta versión, una vez, en un servidor virtual de 4 procesadores que hacía también otro trabajo. La orden de
más abajo dio ahí de 0,16 a 0,18 ms. Su disco no se protege de un corte de luz como uno común, y por eso es más rápido. Las otras son estimaciones a partir de menos archivos. Con un disco de 0,6 ms o menos, el objetivo es de 30
minutos para esa copia y de 60 para esa restauración.

**Para medir el suyo,** en la carpeta de los datos o en la de las copias, en Linux y macOS. Escribe 1.000 archivos pequeños uno por uno,
los borra, y dice la mediana:

```sh
perl -e '
  use Time::HiRes "time"; use IO::Handle;
  for (1..1000) {
    my $begun = time;
    open my $file, ">", "measure-$_" or die "$!\n";
    print $file "x" x 4096; $file->flush;
    ($^O eq "darwin" ? fcntl($file, 51, 0) : $file->sync) or die "$!\n";
    close $file; push @times, time - $begun; unlink "measure-$_";
  }
  printf "%.2f ms\n", 1000 * (sort { $a <=> $b } @times)[500];'
```

En Windows, en PowerShell:

```powershell
$times = foreach ($number in 1..1000) {
  $clock = [Diagnostics.Stopwatch]::StartNew()
  $file = [IO.File]::Create("$PWD\measure-$number")
  $file.Write([byte[]]::new(4096), 0, 4096)
  $file.Flush($true)
  $file.Close()
  $clock.Elapsed.TotalMilliseconds
  Remove-Item "measure-$number"
}
"{0:N2} ms" -f ($times | Sort-Object)[500]
```

## En un contenedor

Con los nombres de [Instalar](install.md). La carpeta de las copias tiene que ser del usuario 65532:

```sh
sudo install -d -o 65532 -g 65532 /mnt/backups
nucifraga() {
  docker run --rm --network none --volume nucifraga:/var/lib/nucifraga --volume /etc/nucifraga:/etc/nucifraga:ro \
    --volume /mnt/backups:/mnt/backups ghcr.io/eribertocz/nucifraga:0.1.0 "$@"
}
nucifraga backup /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
nucifraga verify-backup /mnt/backups/2027-01-15

docker stop nucifraga
nucifraga restore /mnt/backups/2027-01-15 --config /etc/nucifraga/nucifraga.toml
docker start nucifraga
```
