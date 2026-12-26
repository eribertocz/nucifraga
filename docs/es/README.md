# Guía de Nucifraga 0.1

Esta versión son los cimientos: se instala, se revisa, se copia, se restaura y se retira. **Todavía nadie entra en ella**, y no se
conecta a nada de fuera: ni a un proveedor de identidad, ni a otro módulo, ni a un modelo de IA. Lo que trae cada versión está en
[el plan de versiones](../../spec/roadmap.md), en inglés.

| Para | Lea |
|---|---|
| Instalarlo e iniciarlo | [Instalar](install.md) |
| No perder nada | [Copiar y restaurar](backup.md) |
| Cambiar de versión, o volver a la anterior | [Actualizar](upgrade.md) |
| Resolver un fallo | [Cuando algo falla](problems.md) |
| Quitarlo | [Retirarlo](withdraw.md) |

## Cómo están escritas las órdenes de esta guía

Pegue cada bloque entero. Muestra cada orden antes de hacerla, con un `+` (en Windows, no), y **se detiene en la primera que falla**: la
última línea con un `+` es la que lo detuvo, y no se hizo nada de lo que va después. Ningún bloque reemplaza una clave, un secreto, una
configuración ni el programa que tenía: se detiene antes.

Si se detiene en un `test` o en un `mkdir`, lo que nombra ya está ahí, de otra vez. Mire qué es antes de borrarlo. Si se detiene a la mitad,
corrija lo que dice y siga desde esa línea, sin sus espacios, y no desde el principio.

Si lo instaló `ornis`, también es `ornis` quien lo inicia, lo copia, lo actualiza y lo retira. Esta guía es para hacerlo a mano.

**Revisado por su propio proyecto; sin una revisión independiente de fuera.** Para avisar de una vulnerabilidad en privado, lea
[`SECURITY.md`](../../SECURITY.md), en inglés.
