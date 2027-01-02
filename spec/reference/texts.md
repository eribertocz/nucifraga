# Texts

## Purpose

The exact texts that a person reads and that belong to no sketch (FLU-11.5), in both languages, by the version that
shows them first. One that is needed and is not here, in a sketch or in a rule is a defect of the specification.

**Depends on:** `../behavior/errors.md`, `codes.md`.

## TXT-1 Rules

- **TXT-1.1.** An error has three parts, `happened`, `not_done` and `next`, which are `message`, `did_not_happen` and `what_to_do` of `nucifraga.error`. In a `nucifraga.report`, `message` is the first two, one after the other. Without `--json`, each finding is one line with its code and the three parts; then the notes; and last, the sentence of the end; where TXT-3 has more than one for a command, all of them, in its order. A report has the first 1,000 findings, and {count} in the sentence of the end counts all of them; of more than 1,000 notes, the first ones and `notes.more`.
- **TXT-1.2.** What is between braces is filled by the program and never translated, but {admitted} and {reason}, which have their own texts. A path in braces is one that the person wrote, or one inside the storage, relative to it; no other is shown (ERR-1.4). A value that was written in the configuration is never repeated, only its key (which is what is on the left of the `=`, whatever somebody wrote there), **with these exceptions**, which only who operates the computer sees, in a command or in the log: `server.address`, the address and port where it listens, and `storage.path`. An answer of HTTP never has them. {undo} and {keep} are the whole order of STO-4.10, with its `--config`, ready to be copied. If that path has to be cut, has a character that is written as its number (TXT-1.5) or does not fit, all of it is `…`: an order that is copied then fails, and never works on another configuration. {inside} is the path, inside the folder of {path}, of what the disk refused; or that folder itself, written as {path}.
- **TXT-1.3.** In Spanish the person is addressed as `usted`, as in `ornis`, and nobody is blamed. No technical word where there is a common one. No exclamation, no apology and no promise.
- **TXT-1.4.** The key is stable; the text may improve. `tools/texts.py` fails if a language, a part or a word between braces is missing, or if a code of a version has no text.
- **TXT-1.5.** **What fills the braces.** A value of more than 100 characters keeps the first 60 and the last 39 with `…` between them, and a character that is not seen, or not well, is written as its number, `U+001B`: those of control, every space but U+0020, U+00AD, U+034F, U+061C, U+115F, U+1160, U+17B4, U+17B5, U+180B to U+180F, U+200B to U+200F, U+2028 to U+202E, U+2060 to U+206F, U+2800, U+3164, U+FE00 to U+FE0F, U+FEFF, U+FFA0, U+FFF0 to U+FFFB, U+13430 to U+1343F, U+1BCA0 to U+1BCA3, U+1D173 to U+1D17A and U+E0000 to U+E0FFF; and in a path also a U+0020 at the beginning or at the end of any of its parts. In a name of a file that is not text, each byte that is not is written as `%FF`. With every value at its longest, no text passes the 500 characters that a report admits. {commands}, {admitted} and the paths inside the storage are never cut, but one of what is not of Nucifraga keeps its first 300 characters, and {inside}, which goes beside another path, is cut as any other value. `about` is cut in the same way, except a path inside the storage. {date} is `2026-12-23 10:00 UTC`. {size} and {limit} have one decimal and KiB, MiB or GiB, with a comma in Spanish: `1,5 GiB`. {near} is the most alike by letters; when there is none alike, the sentence that has it is left out.

## TXT-2 Errors of 0.1

The key is that of the code in lower case and, if it has several cases, the case.

| Code, case | Part | English | Spanish |
|---|---|---|---|
| `NUC_API_INTERNAL` | happened | Something failed inside Nucifraga. | Algo falló dentro de Nucifraga. |
| | not_done | It is not known whether it was finished. | No se sabe si llegó a terminar. |
| | next | Try once more. If it fails again, give this number to your administrator: {request}. | Inténtelo una vez más. Si vuelve a fallar, dé este número a su administrador: {request}. |
| `NUC_API_INTERNAL`, in a command | happened | Something failed inside Nucifraga. | Algo falló dentro de Nucifraga. |
| | not_done | It is not known whether it was finished. | No se sabe si llegó a terminar. |
| | next | Try once more. If it fails again, send what this command wrote to whoever helps you. | Inténtelo una vez más. Si vuelve a fallar, envíe lo que escribió esta orden a quien le ayuda. |
| `NUC_API_ROUTE` | happened | That address does not exist. | Esa dirección no existe. |
| | not_done | Nothing was changed. | No se cambió nada. |
| | next | Check the address. | Revise la dirección. |
| `NUC_LIM_TOO_LARGE` | happened | What was sent is larger than what is admitted: {limit}. | Lo que se envió es más grande de lo que se admite: {limit}. |
| | not_done | It was not read and nothing was changed. | No se leyó y no se cambió nada. |
| | next | Send less, or send it in parts. | Envíe menos, o envíelo por partes. |
| `NUC_DEL_COMMAND`, unknown | happened | The command {command} does not exist. | La orden {command} no existe. |
| | not_done | Nothing was done. | No se hizo nada. |
| | next | Did you mean {near}? These are the commands: {commands}. | ¿Quiso decir {near}? Estas son las órdenes: {commands}. |
| `NUC_DEL_COMMAND`, none | happened | No command was given. | No se indicó ninguna orden. |
| | not_done | Nothing was done. | No se hizo nada. |
| | next | These are the commands: {commands}. | Estas son las órdenes: {commands}. |
| `NUC_DEL_COMMAND`, form | happened | The command {command} is not written that way. | La orden {command} no se escribe así. |
| | not_done | Nothing was done. | No se hizo nada. |
| | next | Write it like this: {form}. | Escríbala así: {form}. |
| `NUC_DEL_COMMAND`, inside | happened | {path} is inside a folder that Nucifraga uses, or holds one. | {path} está dentro de una carpeta que usa Nucifraga, o contiene una. |
| | not_done | Nothing was written or deleted. | No se escribió ni se borró nada. |
| | next | Give a folder apart, better on another disk. | Indique una carpeta aparte, mejor en otro disco. |
| `NUC_DEL_COMMAND`, file | happened | {path} cannot be read, or is not what this command expects. | {path} no se puede leer, o no es lo que espera esta orden. |
| | not_done | Nothing was written or deleted. | No se escribió ni se borró nada. |
| | next | Check the path. It should be this: {admitted}. | Revise la ruta. Debe ser esto: {admitted}. |
| `NUC_DEL_COMMAND_LATER` | happened | {command} is not in this version, {version}. | {command} no está en esta versión, {version}. |
| | not_done | Nothing was done. | No se hizo nada. |
| | next | It comes in version {later}. | Llega en la versión {later}. |
| `NUC_DEL_CONFIGURATION`, unreadable | happened | The configuration file {file} cannot be read. | No se puede leer el archivo de configuración {file}. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Check that it exists and that the account of Nucifraga can read it. | Compruebe que existe y que la cuenta de Nucifraga puede leerlo. |
| `NUC_DEL_CONFIGURATION`, form | happened | The configuration file is not valid TOML at line {line}. | El archivo de configuración no es TOML válido en la línea {line}. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Correct that line. | Corrija esa línea. |
| `NUC_DEL_CONFIGURATION`, unknown key | happened | The key {key} does not exist. | La clave {key} no existe. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | The nearest one is {near}. Correct the name or remove the key. | La más parecida es {near}. Corrija el nombre o quite la clave. |
| `NUC_DEL_CONFIGURATION`, missing | happened | The key {key} is missing. | Falta la clave {key}. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Add it. It admits this: {admitted}. | Agréguela. Admite esto: {admitted}. |
| `NUC_DEL_CONFIGURATION`, value | happened | The value of {key} is not valid. | El valor de {key} no es válido. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | It admits this: {admitted}. | Admite esto: {admitted}. |
| `NUC_DEL_CONFIGURATION`, secret as a value | happened | {key} holds a secret written in the file. | {key} tiene un secreto escrito en el archivo. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Put the secret in a file of its own and write here its path: { file = "path" }. If others could read this file, change the secret. | Ponga el secreto en un archivo aparte y escriba aquí su ruta: { file = "ruta" }. Si otros pudieron leer este archivo, cambie el secreto. |
| `NUC_DEL_CONFIGURATION`, secret file | happened | The file of {key} cannot be read, or does not have the expected form. | El archivo de {key} no se puede leer, o no tiene la forma esperada. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Check that it exists, that the account of Nucifraga can read it and that it was not cut. | Compruebe que existe, que la cuenta de Nucifraga puede leerlo y que no está cortado. |
| `NUC_DEL_CONFIGURATION`, network disk | happened | The folder of {key} is on a disk of the network. | La carpeta de {key} está en un disco de red. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Give a folder on a disk of this computer. A disk of the network does serve for the backups. | Indique una carpeta en un disco de este equipo. Un disco de red sí sirve para las copias de seguridad. |
| `NUC_DEL_CONFIGURATION`, together | happened | {key} and {other} do not agree. | {key} y {other} no concuerdan. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | {reason} | {reason} |
| `NUC_DEL_CONFIGURATION`, later | happened | {key} does not work yet in this version, {version}. | {key} todavía no funciona en esta versión, {version}. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Use {other}, or version {later}. | Use {other}, o la versión {later}. |
| `NUC_DEL_LISTEN` | happened | Nucifraga cannot listen on {address}, port {port}. | Nucifraga no puede escuchar en {address}, puerto {port}. |
| | not_done | It did not start and nothing was changed. | No se inició y no se cambió nada. |
| | next | Stop the program that uses that port, or change server.listen_port. | Detenga el programa que usa ese puerto, o cambie server.listen_port. |
| `NUC_DEL_NOT_ANSWERING` | happened | Nucifraga does not answer at {address}. | Nucifraga no responde en {address}. |
| | not_done | Nothing was changed. | No se cambió nada. |
| | next | Check whether it is started. If it is, look at its last log line. | Compruebe si está iniciado. Si lo está, mire la última línea de su registro. |
| `NUC_DEL_NOT_ANSWERING`, not ready | happened | Nucifraga is started at {address}, but it is not ready. | Nucifraga está iniciado en {address}, pero todavía no está listo. |
| | not_done | Nothing was changed. | No se cambió nada. |
| | next | Wait a minute. If it goes on like this, look at its last log line. | Espere un minuto. Si sigue así, mire la última línea de su registro. |
| `NUC_DEL_STATE_NEWER` | happened | The data was written by a newer version of Nucifraga. | Los datos los escribió una versión más nueva de Nucifraga. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | Use that version. To go back to this one, restore the backup made before the upgrade. | Use esa versión. Para volver a esta, restaure la copia de seguridad hecha antes de actualizar. |
| `NUC_STO_DAMAGED`, item | happened | This is damaged or missing: {path}. | Esto está dañado o falta: {path}. |
| | not_done | It was not used and nothing else was touched. | No se usó y no se tocó nada más. |
| | next | Keep the folder as it is, and restore the last backup that verifies. | Deje la carpeta como está, y restaure la última copia de seguridad que pase la verificación. |
| `NUC_STO_DAMAGED`, left by a restore | happened | What a restore left is damaged: {path}. | Lo que dejó una restauración está dañado: {path}. |
| | not_done | It was not used. | No se usó. |
| | next | Keep this folder as it is. Restore the last backup that verifies in an empty folder, with --to, and put that folder in storage.path. | Deje esta carpeta como está. Restaure la última copia de seguridad que pase la verificación en una carpeta vacía, con --to, y ponga esa carpeta en storage.path. |
| `NUC_STO_DAMAGED`, not of the restore | happened | A restore was left half done, and there is something that it does not expect: {path}. | Una restauración quedó a medias, y hay algo que no espera: {path}. |
| | not_done | It was not used or touched. | No se usó ni se tocó. |
| | next | Move it out of the data folder, without deleting it, and try again. If another thing is named then, move that one too. If it fails for another reason, restore the last backup that verifies in an empty folder, with --to, and put that folder in storage.path. | Muévalo fuera de la carpeta de datos, sin borrarlo, e inténtelo de nuevo. Si entonces se nombra otra cosa, muévala también. Si falla por otro motivo, restaure la última copia de seguridad que pase la verificación en una carpeta vacía, con --to, y ponga esa carpeta en storage.path. |
| `NUC_STO_DAMAGED`, in the way of a restore | happened | Something is in a place that a restore needs: {path}. | Hay algo en un lugar que una restauración necesita: {path}. |
| | not_done | It was not used or touched. | No se usó ni se tocó. |
| | next | Move it out of this folder. That alone needs no restore, and until then restore does not work here. | Sáquelo de esta carpeta. Eso solo no pide restaurar, y hasta entonces restore no funciona aquí. |
| `NUC_STO_DAMAGED`, folder | happened | The storage folder holds something that is not of Nucifraga, or lacks its first file. | La carpeta de datos tiene algo que no es de Nucifraga, o le falta su primer archivo. |
| | not_done | Nothing was started or touched. | No se inició ni se tocó nada. |
| | next | Check that storage.path is the right folder. For a new installation, give an empty one. | Compruebe que storage.path es la carpeta correcta. Para una instalación nueva, indique una vacía. |
| `NUC_STO_DAMAGED`, in a backup | happened | The backup is not complete or was altered: {path}. | La copia de seguridad no está completa o fue alterada: {path}. |
| | not_done | It was not used and nothing was touched. | No se usó y no se tocó nada. |
| | next | Use another backup. | Use otra copia de seguridad. |
| `NUC_STO_DAMAGED`, more | happened | There are {count} more like these. | Hay {count} más como estos. |
| | not_done | They are not shown, so that the list is not too long. | No se muestran para no alargar la lista. |
| | next | Use another backup. | Use otra copia de seguridad. |
| `NUC_STO_DAMAGED`, while backing up | happened | What had to be copied is damaged: {path}. | Lo que había que copiar está dañado: {path}. |
| | not_done | The backup was not made. The data was not touched. | No se hizo la copia. Los datos no se tocaron. |
| | next | Keep the earlier backups. To copy everything as it is, with a note of what is damaged, repeat it with --with-damage. | Conserve las copias anteriores. Para copiarlo todo como está, con lo dañado anotado, repítalo con --with-damage. |
| `NUC_STO_DAMAGED`, backing up, essential | happened | A file without which no backup would serve is damaged: {path}. | Está dañado un archivo sin el que ninguna copia serviría: {path}. |
| | not_done | The backup was not made. The data was not touched. | No se hizo la copia. Los datos no se tocaron. |
| | next | Keep the earlier backups, and restore the last one that verifies. | Conserve las copias anteriores, y restaure la última que pase la verificación. |
| `NUC_STO_DAMAGED`, more, backing up | happened | There are {count} more like these. | Hay {count} más como estos. |
| | not_done | They are not shown, so that the list is not too long. | No se muestran para no alargar la lista. |
| | next | Keep the earlier backups. First solve the ones shown, and try again. | Conserve las copias anteriores. Resuelva primero los que se muestran, e inténtelo de nuevo. |
| `NUC_STO_KEY` | happened | The key of storage.key does not open the data. | La clave de storage.key no abre los datos. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | Write in storage.key the path of the file with which the data was written. Without it, nobody can open them. | Escriba en storage.key la ruta del archivo con el que se escribieron los datos. Sin él, nadie puede abrirlos. |
| `NUC_STO_KEY`, one key | happened | The rest opens with storage.key, but not this key, which is needed for everything new: {path}. | Lo demás se abre con storage.key, pero no esta clave, que hace falta para todo lo nuevo: {path}. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | With Nucifraga stopped, put back the file of that key from a backup made with this same storage.key. | Con Nucifraga detenido, vuelva a poner el archivo de esa clave desde una copia de seguridad hecha con esta misma storage.key. |
| `NUC_STO_KEY`, half changed | happened | Some of the data opens with the old key and some with the new one: a change of key was left half done. | Una parte de los datos se abre con la clave anterior y otra con la nueva: un cambio de clave quedó a medias. |
| | not_done | Nothing was lost and nothing was touched. | No se perdió ni se tocó nada. |
| | next | Leave storage.key as it was, and run nucifraga keys change again with the same new file. | Deje storage.key como estaba y ejecute otra vez nucifraga keys change con el mismo archivo nuevo. |
| `NUC_STO_KEY`, another change | happened | Another change of key was left half done, with another new file. | Otro cambio de clave quedó a medias, con otro archivo nuevo. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | Finish that one first, with the file that was used then. | Termine primero ese, con el archivo que se usó entonces. |
| `NUC_STO_DAMAGED`, key | happened | A key is damaged: {path}. | Una clave está dañada: {path}. |
| | not_done | No key was changed. | No se cambió ninguna clave. |
| | next | Restore the last backup that verifies. To change the others and leave this one as it is, repeat it with --with-damage. | Restaure la última copia de seguridad que pase la verificación. Para cambiar las demás y dejar esta como está, repítalo con --with-damage. |
| `NUC_STO_DAMAGED`, more, key | happened | There are {count} more like these. | Hay {count} más como estas. |
| | not_done | They are not shown, so that the list is not too long. | No se muestran para no alargar la lista. |
| | next | Restore the last backup that verifies. To change the others and leave these as they are, repeat it with --with-damage. | Restaure la última copia de seguridad que pase la verificación. Para cambiar las demás y dejar estas como están, repítalo con --with-damage. |
| `NUC_STO_LOCKED`, restore | happened | A restore was left half done. | Una restauración quedó a medias. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | Start Nucifraga, which finishes it, or repeat the restore with the same backup. Then try again. | Inicie Nucifraga, que la termina, o repita la restauración con la misma copia. Después inténtelo de nuevo. |
| `NUC_STO_NOTHING_KEPT` | happened | Nothing is kept from before a restore. | No se conserva nada de antes de una restauración. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | To return to an earlier state, restore a backup of then. | Para volver a un estado anterior, restaure una copia de seguridad de entonces. |
| `NUC_STO_LOCKED`, restored before | happened | There is already a restore, and what there was before it is still kept. | Ya hay una restauración, y todavía se conserva lo que había antes. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | To go back: {undo}. If what was restored is right, first run {keep}, and then restore the other one. | Para volver atrás: {undo}. Si lo restaurado es correcto, ejecute primero {keep}, y después restaure la otra copia. |
| `NUC_STO_LOCKED` | happened | Another Nucifraga is using the same data. | Otro Nucifraga está usando los mismos datos. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | Wait until it ends, or stop it, and try again. | Espere a que termine, o deténgalo, e inténtelo de nuevo. |
| `NUC_STO_NOT_EMPTY`, folder | happened | The folder {path} is not empty. | La carpeta {path} no está vacía. |
| | not_done | Nothing was written or deleted. | No se escribió ni se borró nada. |
| | next | Give an empty folder, or one that does not exist yet. | Indique una carpeta vacía, o una que todavía no exista. |
| `NUC_STO_NOT_EMPTY`, keys | happened | There are already keys in {path}. | Ya hay claves en {path}. |
| | not_done | They were not touched and no new ones were made. | No se tocaron y no se crearon otras. |
| | next | Do not delete them: without them the data cannot be opened. For new ones, give another folder. | No las borre: sin ellas los datos no se pueden abrir. Para crear otras, indique otra carpeta. |
| `NUC_STO_UNAVAILABLE`, access | happened | The folder {path} cannot be read or written. | No se puede leer o escribir en la carpeta {path}. |
| | not_done | What was not confirmed as saved was not saved. | Lo que no se confirmó como guardado no se guardó. |
| | next | Check that the disk is connected and that the account of Nucifraga may write there. | Compruebe que el disco está conectado y que la cuenta de Nucifraga puede escribir ahí. |
| `NUC_STO_UNAVAILABLE`, full | happened | There is no space left on the disk of {path}. | No queda espacio en el disco de {path}. |
| | not_done | What was not confirmed as saved was not saved. | Lo que no se confirmó como guardado no se guardó. |
| | next | Free space there. Do not delete anything inside that folder. | Libere espacio en ese disco. No borre nada dentro de esa carpeta. |
| `NUC_STO_UNAVAILABLE`, backing up | happened | What had to be copied cannot be read: {path}. | Lo que había que copiar no se puede leer: {path}. |
| | not_done | The backup was not made. The data was not touched. | No se hizo la copia. Los datos no se tocaron. |
| | next | Check that the disk is connected and that this account may read it, and try again. If it can no longer be read, --with-damage copies the rest and notes it. | Compruebe que el disco está conectado y que esta cuenta puede leerlo, e inténtelo de nuevo. Si ya no se puede leer, --with-damage copia lo demás y lo anota. |
| `NUC_STO_UNAVAILABLE`, backing up, essential | happened | Something without which no backup would serve cannot be read: {path}. | No se puede leer algo sin lo que ninguna copia serviría: {path}. |
| | not_done | The backup was not made. The data was not touched. | No se hizo la copia. Los datos no se tocaron. |
| | next | Keep the earlier backups. Check that the disk is connected and that this account may read it, and try again. | Conserve las copias anteriores. Compruebe que el disco está conectado y que esta cuenta puede leerlo, e inténtelo de nuevo. |
| `NUC_STO_UNAVAILABLE`, backup full | happened | There is no space for the backup in {path}. | No hay espacio para la copia de seguridad en {path}. |
| | not_done | The backup was not made. The data was not touched. | No se hizo la copia. Los datos no se tocaron. |
| | next | Free space there or use another disk, and try again. | Libere espacio ahí o use otro disco, e inténtelo de nuevo. |
| `NUC_STO_UNAVAILABLE`, restore cut | happened | The disk of {path} refused {inside}, and the restore was left half done. | El disco de {path} rechazó {inside}, y la restauración quedó a medias. |
| | not_done | It was not finished. What was being put in place is complete. | No se terminó. Lo que se estaba poniendo en su lugar está completo. |
| | next | Check the disk, and that nothing inside that folder is open or mounted. Then start Nucifraga, which finishes it, or repeat the same order. Do not delete anything there. | Compruebe el disco, y que nada dentro de esa carpeta esté abierto o montado. Después inicie Nucifraga, que la termina, o repita la misma orden. No borre nada ahí. |
| `NUC_STO_UNAVAILABLE`, restore cut, apart | happened | The disk of {path} refused {inside}, and the restore was left half done there. | El disco de {path} rechazó {inside}, y la restauración quedó a medias ahí. |
| | not_done | What is in that folder does not serve yet. The data in use was not touched. | Lo que hay en esa carpeta todavía no sirve. Los datos en uso no se tocaron. |
| | next | Check the disk and repeat the same order, which finishes it, or give another folder. | Compruebe el disco y repita la misma orden, que la termina, o indique otra carpeta. |
| `NUC_STO_UNAVAILABLE`, not restored | happened | The disk of {path} refused {inside}, and nothing was restored. | El disco de {path} rechazó {inside}, y no se restauró nada. |
| | not_done | What is in place now was not touched. | No se tocó lo que hay ahora. |
| | next | Check the disk, and repeat the same order before starting Nucifraga. | Compruebe el disco, y repita la misma orden antes de iniciar Nucifraga. |
| `NUC_STO_UNAVAILABLE`, not restored, apart | happened | The disk of {path} refused {inside}, and nothing was restored there. | El disco de {path} rechazó {inside}, y ahí no se restauró nada. |
| | not_done | What is in that folder does not serve. The data in use was not touched. | Lo que hay en esa carpeta no sirve. Los datos en uso no se tocaron. |
| | next | Check the disk and repeat the same order, or give another folder. | Compruebe el disco y repita la misma orden, o indique otra carpeta. |
| `NUC_STO_UNAVAILABLE`, not certain | happened | The disk of {path} refused {inside}. All is in its place, but it is not certain that a power cut would leave it so. | El disco de {path} rechazó {inside}. Todo está en su lugar, pero no es seguro que siguiera así tras un corte de luz. |
| | not_done | The last step was not confirmed. | No se confirmó el último paso. |
| | next | Check the disk, and start Nucifraga, which finishes it. Do not repeat the order. | Compruebe el disco, e inicie Nucifraga, que lo termina. No repita la orden. |
| `NUC_STO_UNAVAILABLE`, not certain, apart | happened | The disk of {path} refused {inside}. All was restored there, but it is not certain that a power cut would leave it so. | El disco de {path} rechazó {inside}. Todo se restauró ahí, pero no es seguro que siguiera así tras un corte de luz. |
| | not_done | The last step was not confirmed. The data in use was not touched. | No se confirmó el último paso. Los datos en uso no se tocaron. |
| | next | Check the disk, and restore again in another folder. | Compruebe el disco, y restaure de nuevo en otra carpeta. |
| `NUC_STO_UNAVAILABLE`, not begun | happened | The disk of {path} refused {inside}. An earlier restore was finished, and what was asked now did not begin. | El disco de {path} rechazó {inside}. Se terminó una restauración anterior, y lo que se pidió ahora no empezó. |
| | not_done | What is in place now is what that earlier restore left. | Lo que hay ahora es lo que dejó esa restauración anterior. |
| | next | Check the disk, and repeat the same order before starting Nucifraga. | Compruebe el disco, y repita la misma orden antes de iniciar Nucifraga. |
| `NUC_STO_UNAVAILABLE`, not accepted | happened | The disk of {path} refused {inside}. It is not certain that what there was before was deleted. | El disco de {path} rechazó {inside}. No es seguro que se borrara lo que había antes. |
| | not_done | Nothing else was changed. | No se cambió nada más. |
| | next | Check the disk and repeat the same order. If it says that nothing is kept, there is nothing more to do. | Compruebe el disco y repita la misma orden. Si dice que no se conserva nada, no hay nada más que hacer. |
| `NUC_STO_UNAVAILABLE`, kind of disk | happened | The format of the disk of {path} does not serve for the data of Nucifraga. | El formato del disco de {path} no sirve para los datos de Nucifraga. |
| | not_done | Nothing was started or touched. | No se inició ni se tocó nada. |
| | next | Use a disk with ext4, XFS, APFS or NTFS. Those of many USB sticks, exFAT and FAT32, do not serve. | Use un disco con ext4, XFS, APFS o NTFS. Los de muchas memorias USB, exFAT y FAT32, no sirven. |

**From 0.2,** these; one that is also above takes its place:

| From 0.2: code, case | Part | English | Spanish |
|---|---|---|---|
| `NUC_DEL_CONFIGURATION`, form | happened | {file}, line {line}: this is not valid TOML. | {file}, línea {line}: esto no es TOML válido. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Correct that line. A key is written name = value, and a text goes between quotes. | Corrija esa línea. Una clave se escribe nombre = valor, y un texto va entre comillas. |
| `NUC_DEL_CONFIGURATION`, unknown key | happened | {file}, line {line}: the key {key} does not exist. | {file}, línea {line}: la clave {key} no existe. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | The nearest one is {near}. Correct the name, or remove the line. | La más parecida es {near}. Corrija el nombre, o quite la línea. |
| `NUC_DEL_CONFIGURATION`, missing | happened | {file}, line {line}: the key {key} is missing. | {file}, línea {line}: falta la clave {key}. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Add it. It admits this: {admitted}. | Agréguela. Admite esto: {admitted}. |
| `NUC_DEL_CONFIGURATION`, value | happened | {file}, line {line}: the value of {key} is not valid. | {file}, línea {line}: el valor de {key} no es válido. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | It admits this: {admitted}. | Admite esto: {admitted}. |
| `NUC_DEL_CONFIGURATION`, secret as a value | happened | {file}, line {line}: {key} holds a secret written in the file. | {file}, línea {line}: {key} tiene un secreto escrito en el archivo. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Put the secret in a file of its own and write here its path: { file = "path" }. If others could read this file, change the secret. | Ponga el secreto en un archivo aparte y escriba aquí su ruta: { file = "ruta" }. Si otros pudieron leer este archivo, cambie el secreto. |
| `NUC_DEL_CONFIGURATION`, secret file | happened | {file}, line {line}: the file of {key} cannot be read, or does not have the expected form. | {file}, línea {line}: el archivo de {key} no se puede leer, o no tiene la forma esperada. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Check that it exists, that the account of Nucifraga can read it and that it was not cut. | Compruebe que existe, que la cuenta de Nucifraga puede leerlo y que no está cortado. |
| `NUC_DEL_CONFIGURATION`, network disk | happened | {file}, line {line}: the folder of {key} is on a disk of the network. | {file}, línea {line}: la carpeta de {key} está en un disco de red. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Give a folder on a disk of this computer. A disk of the network does serve for the backups. | Indique una carpeta en un disco de este equipo. Un disco de red sí sirve para las copias de seguridad. |
| `NUC_DEL_CONFIGURATION`, together | happened | {file}, line {line}: {key} and {other} do not agree. | {file}, línea {line}: {key} y {other} no concuerdan. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | {reason} | {reason} |
| `NUC_DEL_CONFIGURATION`, later | happened | {file}, line {line}: {key} does not work yet in this version, {version}. | {file}, línea {line}: {key} todavía no funciona en esta versión, {version}. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Use {other}, or version {later}. | Use {other}, o la versión {later}. |
| `NUC_DEL_CONFIGURATION`, place of another | happened | {file}, line {line}: the outside place of {key} belongs to another installation. | {file}, línea {line}: el lugar externo de {key} es de otra instalación. |
| | not_done | Nothing was started or changed. | No se inició ni se cambió nada. |
| | next | Give a place of its own for this installation. If you restored a copy apart, give it another one, or none. | Indique un lugar propio para esta instalación. Si restauró una copia aparte, dele otro, o ninguno. |
| `NUC_STO_DAMAGED`, of another installation | happened | The outside copy is of another installation: {path}. | La copia externa es de otra instalación: {path}. |
| | not_done | Nothing was checked. | No se comprobó nada. |
| | next | Give the data and the outside copy of the same installation. If they are, keep both as they are: that file was changed. | Indique los datos y la copia externa de la misma instalación. Si lo son, déjelos como están: ese archivo fue cambiado. |
| `NUC_STO_UNAVAILABLE`, verifying | happened | This cannot be read: {path}. | No se puede leer: {path}. |
| | not_done | The record was not verified, so it is not known whether it was altered. | No se verificó el registro, así que no se sabe si lo alteraron. |
| | next | Check that the disk is connected and that this account may read that folder and everything inside it, and try again. | Compruebe que el disco está conectado y que esta cuenta puede leer esa carpeta y todo lo que tiene dentro, e inténtelo de nuevo. |
| `NUC_AUD_BROKEN`, altered | happened | The record was altered or is damaged here: {path}. | El registro fue alterado o está dañado aquí: {path}. |
| | not_done | What comes after that place in the same part was not checked. | No se comprobó lo que sigue a ese lugar en la misma parte. |
| | next | Keep the data and the outside copy as they are, and tell whoever is responsible for them. The guide says what to do. | Deje los datos y la copia externa como están, y avise a quien responde por ellos. La guía dice qué hacer. |
| `NUC_AUD_BROKEN`, missing | happened | A part of the record is missing: {path}. | Falta una parte del registro: {path}. |
| | not_done | What comes after that place in the same part was not checked. | No se comprobó lo que sigue a ese lugar en la misma parte. |
| | next | Keep the data and the outside copy as they are, and tell whoever is responsible for them. The guide says what to do. | Deje los datos y la copia externa como están, y avise a quien responde por ellos. La guía dice qué hacer. |
| `NUC_AUD_BROKEN`, cut | happened | The record goes back to seal {number}, and the outside copy has up to {outside}. Nobody restored a backup. | El registro vuelve al sello {number}, y la copia externa llega hasta el {outside}. Nadie restauró una copia de seguridad. |
| | not_done | What was done between the two is only in the outside copy. | Lo que se hizo entre los dos solo está en la copia externa. |
| | next | Find out who put back the data. If it was ornis, undoing an upgrade, its note is in the outside place. | Averigüe quién volvió a poner esos datos. Si fue ornis, al deshacer una actualización, su nota está en el lugar externo. |
| `NUC_AUD_BROKEN`, key | happened | Seal {number} is signed with a key that you did not accept: {kid}. | El sello {number} está firmado con una clave que usted no aceptó: {kid}. |
| | not_done | What is signed only with it proves nothing. | Lo que solo está firmado con ella no prueba nada. |
| | next | If that key is yours, and you know why it changed, repeat it adding --key with it. If not, treat the record as altered. | Si esa clave es suya, y sabe por qué cambió, repítalo agregando --key con ella. Si no, trate el registro como alterado. |
| `NUC_AUD_BROKEN`, two copies | happened | Another Nucifraga with these same data is writing in the same outside place: {path}. | Otro Nucifraga con estos mismos datos escribe en el mismo lugar externo: {path}. |
| | not_done | Nothing more is sealed, copied or deleted by its age. What is done is still recorded. | No se sella, copia ni borra nada más por antigüedad. Lo que se hace se sigue registrando. |
| | next | Stop the one that is not the good one. Then give the good one another audit.outside_copy, empty, and start it again. Keep the old place. | Detenga el que no sea el bueno. Después dele al bueno otro audit.outside_copy, vacío, y vuelva a iniciarlo. Conserve el lugar anterior. |
| `NUC_AUD_CANNOT_RECORD` | happened | It cannot be written in the record. | No se puede escribir en el registro. |
| | not_done | What could not be recorded was not done. | Lo que no se pudo registrar no se hizo. |
| | next | Check that the disk of storage.path is connected, has space and lets this account write. | Compruebe que el disco de storage.path está conectado, tiene espacio y deja escribir a esta cuenta. |
| `NUC_AUD_CANNOT_RECORD`, done | happened | It was done, but that it ended could not be written in the record. | Se hizo, pero no se pudo escribir en el registro que terminó. |
| | not_done | Nothing has to be repeated. | No hay que repetir nada. |
| | next | Check that the disk of storage.path is connected and has space before starting Nucifraga. | Compruebe que el disco de storage.path está conectado y tiene espacio antes de iniciar Nucifraga. |
| `NUC_AUD_NO_OUTSIDE_COPY`, late | happened | The record has not been copied outside since {date}: the place does not answer or refuses it. | El registro no se copia fuera desde el {date}: el lugar no responde o lo rechaza. |
| | not_done | Nothing was lost: what is missing is kept here and is copied when it answers. | No se perdió nada: lo que falta se guarda aquí y se copia cuando responda. |
| | next | Check that the place of audit.outside_copy is connected, has space and admits its keys. | Compruebe que el lugar de audit.outside_copy está conectado, tiene espacio y admite sus claves. |
| `NUC_AUD_NO_OUTSIDE_COPY`, looking | happened | The outside place of the record does not answer. | El lugar externo del registro no responde. |
| | not_done | The outside copy was not checked. | No se comprobó la copia externa. |
| | next | Check that the place of audit.outside_copy is connected and admits its keys, and try again. | Compruebe que el lugar de audit.outside_copy está conectado y admite sus claves, e inténtelo de nuevo. |
| `NUC_STO_NOT_CONDITIONAL` | happened | The object store of audit.outside_copy lets a file be written over. | El almacén de objetos de audit.outside_copy deja escribir encima de un archivo. |
| | not_done | It was not used, and nothing was started. | No se usó, y no se inició nada. |
| | next | Use a store that admits If-None-Match when writing, or a folder. The guide says which one was tried. | Use un almacén que admita If-None-Match al escribir, o una carpeta. La guía dice cuál se probó. |
| `NUC_DEL_NOT_ANSWERING`, measures | happened | The place of the measures does not answer: telemetry.otlp_endpoint. | El lugar de las medidas no responde: telemetry.otlp_endpoint. |
| | not_done | Nothing was changed. | No se cambió nada. |
| | next | Check that address. Nucifraga works the same without it. | Compruebe esa dirección. Nucifraga funciona igual sin ella. |
| `NUC_DEL_COMMAND`, folders | happened | This command needs one folder at least to look at. | Esta orden necesita al menos una carpeta que mirar. |
| | not_done | Nothing was checked. | No se comprobó nada. |
| | next | Give --storage with the data or a backup, or --outside with the outside copy, or both. | Indique --storage con los datos o una copia de seguridad, o --outside con la copia externa, o los dos. |
| `NUC_STO_KEY`, of a backup | happened | The key does not open this backup. | La clave no abre esta copia de seguridad. |
| | not_done | Nothing was touched. | No se tocó nada. |
| | next | If the backup is from before a change of key, add --old-key with the file of that time. The configuration stays as it is. | Si la copia es de antes de un cambio de clave, agregue --old-key con el archivo de entonces. La configuración se queda como está. |
| `NUC_DEL_CONFIGURATION`, measures | happened | The place of the measures answers, and does not accept them: telemetry.otlp_endpoint. | El lugar de las medidas responde, pero no las acepta: telemetry.otlp_endpoint. |
| | not_done | Nothing was changed. | No se cambió nada. |
| | next | Check that it admits OTLP over HTTP with Protobuf, and that address. Nucifraga works the same without it. | Compruebe que admite OTLP sobre HTTP con Protobuf, y esa dirección. Nucifraga funciona igual sin ella. |

`{reason}` of the case "together" is one of these:

| Key | English | Spanish |
|---|---|---|
| `together.tls` | Give both the certificate and its key, or neither. | Indique el certificado y su clave, o ninguno de los dos. |
| `together.http` | Without a certificate it listens only on this computer: use https and a certificate, or put 127.0.0.1 in server.listen_address. | Sin certificado solo escucha en este equipo: use https y un certificado, o ponga 127.0.0.1 en server.listen_address. |
| `together.sessions` | The time without use cannot be longer than the longest one of a session. | El tiempo sin uso no puede ser mayor que el máximo de una sesión. |
| `together.repeated` | They are the same, and each one needs its own name. | Son iguales, y cada uno necesita su propio nombre. |
| `together.outside` | A model that is outside needs an https address. | Un modelo de fuera necesita una dirección https. |
| `together.keys` | They are the same key. Remove audit.previous_signing_key once the change is done. | Son la misma clave. Quite audit.previous_signing_key cuando el cambio esté hecho. |
| `together.inside` | One cannot be inside the other: use folders apart. | Uno no puede estar dentro del otro: use carpetas aparte. |

## TXT-3 What the commands of 0.1 say

| Key | English | Spanish |
|---|---|---|
| `check.ok` | The configuration is right. Nothing was started. | La configuración está bien. No se inició nada. |
| `check.failed` | Things to correct: {count}. | Cosas por corregir: {count}. |
| `check.note.no-effect` | {key} has no effect until version {later}. | {key} no tiene efecto hasta la versión {later}. |
| `check.note.time-zone` | Days are counted in UTC, because time_zone is not given. | Los días se cuentan en UTC, porque no se indicó time_zone. |
| `check.note.no-modules` | It is not connected to any module. | No está conectado a ningún módulo. |
| `check.note.no-outside-copy` | The record will have no copy outside this computer (audit.outside_copy). | El registro no tendrá una copia fuera de este equipo (audit.outside_copy). |
| `check.note.key-readable` | Others on this computer can read the file of {key}. Leave it only for the account of Nucifraga. | Otros en este equipo pueden leer el archivo de {key}. Déjelo solo para la cuenta de Nucifraga. |
| `serve.ready` | Nucifraga {version} is ready at {address}. | Nucifraga {version} está listo en {address}. |
| `serve.first` | This is a new installation. | Esta es una instalación nueva. |
| `serve.reload.failed` | {key} could not be read again. The earlier one stays in use. | No se pudo volver a leer {key}. Sigue en uso el anterior. |
| `serve.crowded` | The system lets nobody else connect: it may have no more files to open. Nucifraga keeps trying. | El sistema no deja conectar a nadie más: puede que no le queden archivos que abrir. Nucifraga lo sigue intentando. |
| `serve.few-files` | The system lets Nucifraga open few files: it will attend {count} connections at once, and not {most}. | El sistema deja que Nucifraga abra pocos archivos: atenderá {count} conexiones a la vez, y no {most}. |
| `serve.lost-lines` | Lines of the log that were lost because they could not be written: {count}. | Líneas del registro que se perdieron porque no se pudieron escribir: {count}. |
| `serve.lost-lock` | The folder of the storage was changed or moved while Nucifraga was using it. See that it is the right one, and start Nucifraga again. | La carpeta del almacenamiento se cambió o se movió mientras Nucifraga la usaba. Compruebe que es la correcta y vuelva a iniciar Nucifraga. |
| `serve.stopped` | Nucifraga stopped in order. | Nucifraga se detuvo en orden. |
| `probe.ok` | It answers. | Responde. |
| `keys.new.done` | Two keys were made: {path}. | Se crearon dos claves: {path}. |
| `keys.new.keep` | Keep a copy of storage.key away from this computer and from the backups. Without it nobody can open the data, not even with a backup. | Guarde una copia de storage.key fuera de este equipo y lejos de las copias de seguridad. Sin ella nadie puede abrir los datos, ni siquiera con una copia. |
| `keys.new.windows` | They took the permissions of their folder. Check that only the account of Nucifraga can open it. | Tomaron los permisos de su carpeta. Compruebe que solo la cuenta de Nucifraga puede abrirla. |
| `keys.change.done` | The data opens now with the new key. Before starting, write in the configuration, in storage.key, the path of the new file. | Los datos se abren ahora con la clave nueva. Antes de iniciar, escriba en la configuración, en storage.key, la ruta del archivo nuevo. |
| `keys.change.keep` | Do not delete or replace the old file: the backups made with it need it. | No borre ni reemplace el archivo anterior: las copias de seguridad hechas con él lo necesitan. |
| `backup.done` | The backup is complete: {path}, {size}. | La copia de seguridad está completa: {path}, {size}. |
| `backup.left` | Part of what was written could not be deleted: {path}. Before deleting it by hand, check the destination with nucifraga verify-backup: it may hold a good backup. | No se pudo borrar parte de lo que se había escrito: {path}. Antes de borrarlo a mano, compruebe el destino con nucifraga verify-backup: puede tener una copia buena. |
| `backup.not-copied` | This is not of Nucifraga and was not copied: {path}. | Esto no es de Nucifraga y no se copió: {path}. |
| `backup.key` | It does not include storage.key. Keep that one apart. | No incluye storage.key. Guárdela aparte. |
| `backup.with-damage` | It was copied as it is, also what is damaged. Damaged items: {count}. | Se copió como está, también lo dañado. Elementos dañados: {count}. |
| `verify.ok` | The backup of {date} is complete and unaltered. | La copia de seguridad del {date} está completa y sin alteraciones. |
| `verify.damaged` | This was already damaged when the backup was made: {path}. | Esto ya estaba dañado cuando se hizo la copia: {path}. |
| `restore.damaged` | This was already damaged in the backup: {path}. It stays closed. | Esto ya estaba dañado en la copia: {path}. Queda cerrado. |
| `notes.more` | There are {count} more like these. | Hay {count} más como estos. |
| `restore.done` | The backup of {date} was restored. What was done after that date is not here. | Se restauró la copia de seguridad del {date}. Lo que se hizo después de esa fecha no está aquí. |
| `restore.kept` | What there was before is kept in {path} and takes {size}. If the restore is not the right one, run: {undo}. If it is, this frees that space: {keep}. | Lo que había antes se conserva en {path} y ocupa {size}. Si lo restaurado no es lo correcto, ejecute: {undo}. Si lo es, esto libera ese espacio: {keep}. |
| `restore.kept-unknown` | What there was before is kept in {path}, but the disk does not let all of it be read. Check the disk first. To go back: {undo}. Only if what was restored is right: {keep}, which deletes what there was for ever. | Lo que había antes se conserva en {path}, pero el disco no deja leerlo todo. Compruebe primero el disco. Para volver atrás: {undo}. Solo si lo restaurado es correcto: {keep}, que borra para siempre lo que había. |
| `restore.undone` | What there was before the restore is back. | Volvió lo que había antes de la restauración. |
| `restore.undone-damaged` | This key was already damaged, or did not open, before the restore: {path}. What it encrypts stays closed. | Esta clave ya estaba dañada, o no se abría, antes de la restauración: {path}. Lo que cifra queda cerrado. |
| `restore.accepted` | The restored state stays, and there is no way back to the one before. | Queda lo restaurado, y ya no se puede volver a lo anterior. |
| `restore.apart` | It was restored apart, in {path}. The data in use was not touched. | Se restauró aparte, en {path}. Los datos en uso no se tocaron. |
| `restore.left` | The disk of {path} did not let {inside} be deleted, which is no longer needed. Nucifraga deletes it the next time it starts with that folder. | El disco de {path} no dejó borrar {inside}, que ya no hace falta. Nucifraga lo borra la próxima vez que se inicie con esa carpeta. |
| `restore.resumed` | A restore that had been cut was finished first. | Primero se terminó una restauración que había quedado a medias. |
| `restore.earlier` | An earlier restore was finished. Nothing else was touched. | Se terminó una restauración anterior. No se tocó nada más. |

**From 0.2,** these; one that is also above takes its place:

| From 0.2: key | English | Spanish |
|---|---|---|
| `check.note.signing-key` | The record is signed with the key {kid}. Whoever audits needs that number: keep it outside this computer. | El registro se firma con la clave {kid}. Quien audite necesita ese número: guárdelo fuera de este equipo. |
| `check.note.no-outside-copy` | The record has no copy outside this computer (audit.outside_copy): whoever controls its disk could cut the end of it without being noticed. | El registro no tiene una copia fuera de este equipo (audit.outside_copy): quien controle su disco podría cortarle el final sin que se note. |
| `check.note.backups` | What is deleted can still be opened from a backup during {count} days (retention.backups). | Lo que se borra todavía se puede abrir desde una copia de seguridad durante {count} días (retention.backups). |
| `connections.storage` | The storage opens. It takes {size}. | Los datos se abren. Ocupan {size}. |
| `connections.kind` | {kind}: {size}, {count} files. | {kind}: {size}, {count} archivos. |
| `connections.storage-new` | There is no data yet: it is made at the first start. | Todavía no hay datos: se crean en el primer inicio. |
| `connections.outside` | The outside place answers. Its last seal is number {number}, of {date}. | El lugar externo responde. Su último sello es el número {number}, del {date}. |
| `connections.outside-new` | The outside place answers and is empty. | El lugar externo responde y está vacío. |
| `connections.condition` | Whether it prevents writing over a file is tried at the start. | Si impide escribir encima de un archivo se prueba al iniciar. |
| `connections.measures` | The place of the measures answers. | El lugar de las medidas responde. |
| `connections.ok` | All that is configured answers. Nothing was started or changed. | Todo lo configurado responde. No se inició ni se cambió nada. |
| `serve.upgraded` | The data of version {version} is used now by this one. To go back, restore the backup made before. | Los datos de la versión {version} los usa ahora esta. Para volver atrás, restaure la copia hecha antes. |
| `serve.record-begins` | From now on what Nucifraga does is recorded. Of before there is no record. | Desde ahora se registra lo que hace Nucifraga. De antes no hay registro. |
| `serve.no-outside-copy` | The record has no copy outside this computer (audit.outside_copy). | El registro no tiene una copia fuera de este equipo (audit.outside_copy). |
| `serve.key-changed` | The record is signed from now on with the key {kid}. The old key signed the change. Remove audit.previous_signing_key now. | El registro se firma desde ahora con la clave {kid}. La clave anterior firmó el cambio. Quite ahora audit.previous_signing_key. |
| `check.note.previous-key` | audit.previous_signing_key is no longer needed. Remove it: whoever had that key could use it to alter the record. | audit.previous_signing_key ya no hace falta. Quítela: quien tuviera esa clave podría usarla para alterar el registro. |
| `serve.key-replaced` | The record is signed from now on with the key {kid}, and the old one did not sign the change: whoever audits has to accept both. | El registro se firma desde ahora con la clave {kid}, y la anterior no firmó el cambio: quien audite tiene que aceptar las dos. |
| `serve.clock` | The date is earlier than that of the last seal, or more than two days later. Until somebody confirms it, nothing is deleted because of its age. | La fecha es anterior a la del último sello, o más de dos días posterior. Hasta que alguien la confirme, no se borra nada por antigüedad. |
| `serve.copied` | The outside copy of the record is up to date again. It was late from {date} to {until}. | La copia externa del registro está otra vez al día. Estuvo retrasada del {date} al {until}. |
| `serve.checked` | All that is kept was checked: {count} items, {damaged} damaged. | Se comprobó todo lo guardado: {count} elementos, {damaged} dañados. |
| `serve.restored` | A restore was recorded. What was done between {date} and {until} is only in the outside copy. | Se registró una restauración. Lo que se hizo entre el {date} y el {until} solo está en la copia externa. |
| `keys.new.kid` | The record will be signed with the key {kid}. Whoever audits needs that number: keep it outside this computer. | El registro se firmará con la clave {kid}. Quien audite necesita ese número: guárdelo fuera de este equipo. |
| `restore.old-key` | The backup was made with the old key. What was restored opens now with storage.key. | La copia se hizo con la clave anterior. Lo restaurado se abre ahora con storage.key. |
| `audit.ok` | The record is whole and unaltered, from {date} to {until}: {count} records, {seals} seals. | El registro está completo y sin alteraciones, del {date} al {until}: {count} registros, {seals} sellos. |
| `audit.failed` | Alterations or gaps found: {count}. | Alteraciones o faltas encontradas: {count}. |
| `audit.none` | There is no record here yet. | Aquí todavía no hay registro. |
| `audit.storage-only` | The outside copy was not looked at: if the end of the record was cut, this does not show it. | No se miró la copia externa: si se cortó el final del registro, esto no lo muestra. |
| `audit.outside-only` | Only the outside copy was looked at: its seals follow one another, and what each record says was not seen. | Solo se miró la copia externa: sus sellos se siguen unos a otros, y no se vio lo que dice cada registro. |
| `audit.unsealed` | Records too new to have a seal yet: {count}. | Registros demasiado nuevos para tener sello: {count}. |
| `audit.key-changed` | In seal {number}, of {date}, the key changed to {kid}, signed by both. | En el sello {number}, del {date}, la clave cambió a {kid}, firmado por las dos. |
| `audit.key-replaced` | In seal {number}, of {date}, the key changed to {kid}, and the old one did not sign it. | En el sello {number}, del {date}, la clave cambió a {kid}, y la anterior no lo firmó. |
| `audit.key-unknown` | In seal {number}, of {date}, the key changed to {kid}. Whether the old one signed it cannot be known, because the seal before is not there. | En el sello {number}, del {date}, la clave cambió a {kid}. No se puede saber si la anterior lo firmó, porque falta el sello de antes. |
| `audit.restored` | In seal {number}, of {date}, a backup was restored. The outside copy had up to seal {outside}. | En el sello {number}, del {date}, se restauró una copia de seguridad. La copia externa llegaba hasta el sello {outside}. |
| `audit.restored-unknown` | In seal {number}, of {date}, a backup was restored, and it is not known what there was outside. | En el sello {number}, del {date}, se restauró una copia de seguridad, y no se sabe qué había fuera. |
| `audit.joined` | In seal {number}, of {date}, the outside place answered again after a restore. | En el sello {number}, del {date}, el lugar externo volvió a responder después de una restauración. |
| `audit.expired` | The record begins on {date}: what came before expired. | El registro empieza el {date}: lo anterior venció. |
| `audit.outside-begins` | The outside copy begins with seal {number}, of {date}: it does not have the one before. | La copia externa empieza en el sello {number}, del {date}: no tiene el anterior. |
| `audit.outside-behind` | The outside copy does not have the last seal yet: it has up to seal {outside}. | La copia externa todavía no tiene el último sello: llega hasta el {outside}. |
| `audit.not-joined` | There are seals outside that the record does not have yet: it was restored without seeing the outside place. The next seal joins them: {count}. | Hay sellos externos que el registro todavía no tiene: se restauró sin ver el lugar externo. El próximo sello los une: {count}. |
| `audit.no-list` | Seals outside whose list is not there, because the place was away too long: {count}. Their signature was checked. | Sellos externos sin su lista, porque el lugar faltó demasiado tiempo: {count}. Se comprobó su firma. |

{date} and {until} are written `2027-01-05 14:03 UTC` in both languages. `nucifraga-verify` has inside the texts that begin with `audit.`
and those of the errors that it can give, with the same words; a check compares them with this file.

`version` writes only the name and the number, `nucifraga 0.2.0`, the same in both languages.

## TXT-4 Keys and commands

- **TXT-4.1.** {admitted} and {later} come from here. `Since` is the first version in which the key has effect. It names every key of CFG-2. When what is wrong is inside a table, {admitted} is that of the part that is wrong, never that of the whole table.

| Key of the configuration | Since | English | Spanish |
|---|---|---|---|
| `server.address` | 0.1 | An https address, such as https://nucifraga.example.com; or http://localhost with its port, only on this computer | Una dirección https, como https://nucifraga.example.com; o http://localhost con su puerto, solo en este equipo |
| `server.previous_address` | 0.3 | The address that it had before | La dirección que tenía antes |
| `server.listen_address` | 0.1 | An IP address of this computer, 0.0.0.0 or :: | Una dirección IP de este equipo, 0.0.0.0 o :: |
| `server.listen_port` | 0.1 | A number from 1 to 65535 | Un número de 1 a 65535 |
| `server.tls_certificate` | 0.1 | The complete path of a PEM file | La ruta completa de un archivo PEM |
| `server.tls_key` | 0.1 | The complete path of a PEM file | La ruta completa de un archivo PEM |
| `server.tls_trust_bundle` | 0.2 | The complete path of a PEM file | La ruta completa de un archivo PEM |
| `storage.path` | 0.1 | The complete path of a folder | La ruta completa de una carpeta |
| `storage.key` | 0.1 | { file = "path" }, with a file made by nucifraga keys new | { file = "ruta" }, con un archivo creado por nucifraga keys new |
| `audit.signing_key` | 0.2 | { file = "path" }, with a file made by nucifraga keys new | { file = "ruta" }, con un archivo creado por nucifraga keys new |
| `audit.previous_signing_key` | 0.2 | { file = "path" } | { file = "ruta" } |
| `audit.outside_copy` | 0.2 | A table with path, or with s3 | Una tabla con path, o con s3 |
| `language` | 0.1 | es or en | es o en |
| `time_zone` | 0.4 | A name such as Europe/Madrid, or UTC | Un nombre como Europe/Madrid, o UTC |
| `identity.mode` | 0.3 | provider; from 0.11, also local | provider; desde la 0.11, también local |
| `identity.issuers` | 0.3 | One or more tables, each with id, issuer, client_id and client_secret | Una o más tablas, cada una con id, issuer, client_id y client_secret |
| `identity.role_mapping` | 0.3 | For each group, one of the names of roles | Para cada grupo, uno de los nombres de roles |
| `modules.accipiter` | 0.6 | A table with address | Una tabla con address |
| `modules.mergus` | 0.11 | A table with address | Una tabla con address |
| `modules.menura_project` | 0.12 | The complete path of a folder | La ruta completa de una carpeta |
| `modules.ceyx` | 0.13 | A table with address | Una tabla con address |
| `modules.ornis` | 0.18 | A table with address | Una tabla con address |
| `models` | 0.7 | One or more tables, each with name, address, format and outside | Una o más tablas, cada una con name, address, format y outside |
| `network.proxy` | 0.2 | An https address, without user or password | Una dirección https, sin usuario ni contraseña |
| `telemetry.otlp_endpoint` | 0.2 | An http or https address | Una dirección http o https |
| `mcp.enabled` | 0.21 | true or false | true o false |
| `sessions.idle` | 0.3 | From 5m to 8h | De 5m a 8h |
| `sessions.longest` | 0.3 | From 1h to 24h | De 1h a 24h |
| `retention.record` | 0.2 | From 90d to 3650d | De 90d a 3650d |
| `retention.backups` | 0.2 | From 1d to 3650d | De 1d a 3650d |
| `retention.evidence` | 0.6 | From 1d to 400d | De 1d a 400d |
| `retention.conversations` | 0.8 | From 30d to 1095d | De 30d a 1095d |
| `notices.per_day` | 0.16 | A number from 0 to 10 | Un número de 0 a 10 |
| `limits.missions_per_person` | 0.4 | A number from 1 to 20 | Un número de 1 a 20 |
| `limits.missions_per_replica` | 0.4 | A number from 1 to 500 | Un número de 1 a 500 |
| `limits.kinds` | 0.4 | A time such as "20m", or a number of tokens or calls, between a tenth and ten times the default value | Un tiempo como "20m", o un número de tokens o de llamadas, entre la décima parte y diez veces el valor predeterminado |
| `limits.tokens_per_day` | 0.7 | A whole number, from 1000 | Un número entero, desde 1000 |
| `limits.money_per_month` | 0.7 | A table with currency and amount, the amount greater than 0 | Una tabla con currency y amount, con un amount mayor que 0 |

What goes inside a table has its own words, by its form:

| Key | English | Spanish |
|---|---|---|
| `inside.text` | A text that is not empty | Un texto que no esté vacío |
| `inside.texts` | A list of texts, none of them empty | Una lista de textos, ninguno vacío |
| `inside.truth` | true or false | true o false |
| `inside.address` | An http or https address | Una dirección http o https |
| `inside.issuer` | An https address; or http://localhost with its port, only on this computer | Una dirección https; o http://localhost con su puerto, solo en este equipo |
| `inside.folder` | The complete path of a folder | La ruta completa de una carpeta |
| `inside.file` | The complete path of a file | La ruta completa de un archivo |
| `inside.secret` | { file = "path" }, with the complete path of a file | { file = "ruta" }, con la ruta completa de un archivo |
| `inside.acting` | auto, exchange or resource | auto, exchange o resource |
| `inside.role` | reader, author, administrator, auditor, reader-auditor, author-auditor or administrator-auditor | reader, author, administrator, auditor, reader-auditor, author-auditor o administrator-auditor |
| `inside.format` | chat-completions or messages | chat-completions o messages |
| `inside.currency` | Three capital letters, such as EUR | Tres letras mayúsculas, como EUR |
| `inside.price` | A figure in text, such as "0.25" | Una cifra en texto, como "0.25" |
| `inside.amount` | A figure in text, greater than 0, such as "200" | Una cifra en texto, mayor que 0, como "200" |
| `inside.store-address` | An https address; or http on this computer | Una dirección https; o http en este equipo |
| `inside.object-store` | A table with bucket, region, access_key_id and secret_access_key | Una tabla con bucket, region, access_key_id y secret_access_key |
| `inside.prices` | A table with currency, input_per_million and output_per_million | Una tabla con currency, input_per_million y output_per_million |
| `inside.kind` | A table with time, tokens or calls | Una tabla con time, tokens o calls |

| Argument of a command | Since | English | Spanish |
|---|---|---|---|
| `new key file` | 0.1 | A file made by nucifraga keys new | Un archivo creado por nucifraga keys new |
| `source` | 0.1 | The folder of a backup | La carpeta de una copia de seguridad |
| `directory` | 0.1 | An empty folder, or one that does not exist yet | Una carpeta vacía, o una que todavía no exista |
| `old key file` | 0.2 | The file that storage.key had when the backup was made | El archivo que tenía storage.key cuando se hizo la copia |
| `kid` | 0.2 | The number of a key, of 43 characters, as nucifraga check says it | El número de una clave, de 43 caracteres, como lo dice nucifraga check |
| `storage folder` | 0.2 | The folder of the data, or of a backup | La carpeta de los datos, o de una copia de seguridad |
| `outside folder` | 0.2 | The folder of the outside copy | La carpeta de la copia externa |
| `destination` | 0.1 | An empty folder, or one that does not exist yet | Una carpeta vacía, o una que todavía no exista |

- **TXT-4.2.** The commands that come later, for `NUC_DEL_COMMAND_LATER`: `audit verify`, 0.2; `enroll`, `brake`, `sessions`, `aliases`, `persons`, `support`, `withdraw` and `verify-authority`, 0.3; `replay`, 0.4; `recalculate`, 0.6; `exam`, 0.7. And `check --connections`, 0.2.

## Test cases

| # | Case | Expected | Rule |
|---|---|---|---|
| 1 | A change of the code brings a text that is not in this file | The check fails | TXT-1.4 |
| 2 | A secret written as a value | The answer names the key and never the value | TXT-1.2 |
| 3 | A damaged blob | Its path inside the storage, without that of the computer | TXT-1.2, ERR-1.4 |
