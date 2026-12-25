<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 691423fd4c70 -->
# Sin la app

Para cualquiera que quiera crear y gestionar un grupo de Connect Beyond Borders usando solo ordenadores, sin una app de teléfono. En esta página creas un grupo en un ordenador, añades más ordenadores en tu red local y configuras un segundo administrador.

![Un ordenador Linux sostiene el grupo y añade el Mac y Windows con ocho dígitos](../images/without-app.svg)

Un ordenador que crea un grupo pasa a ser su **dispositivo principal** (llamado *root* en las herramientas de línea de comandos). Una [instalación sin root en Linux](install.md#without-sudo-rootless) nunca puede ser el dispositivo principal, y un contenedor de Docker requiere `CBB_KEYS_IN_FILE=yes` en su entorno antes de guardar claves de grupo.

## 1. Crea el grupo en un ordenador

Elige un ordenador que esté encendido con regularidad (Linux, macOS, Windows o FreeBSD) e [instala Connect Beyond Borders](install.md).

1. Ejecuta en ese ordenador (omite `sudo` en una terminal de administrador en Windows, o haz clic en **Crear un grupo** en la app para Mac o en la app de la bandeja):

   ```sh
   sudo cbb new
   ```

2. Guarda la **hoja de recuperación** que se muestra en pantalla: cuatro líneas de letras y dígitos más un código QR. Imprímela o anótala y guárdala separada de tus dispositivos.

**Resultado:** Este ordenador pasa a ser el dispositivo principal del grupo. En un Mac con chip de Apple o chip T2, o en un PC con Linux o Windows con TPM 2.0, sus claves viven en hardware de seguridad. Sin ninguno de ellos, viven en archivos protegidos, y solo si lo aceptaste (consulta [Claves y atestación](keys.md)). Nada guarda una copia de la hoja de recuperación: es la única forma de mover el grupo si se pierde este ordenador.

## 2. Añade ordenadores en la red local

Instala Connect Beyond Borders en cada ordenador adicional de la misma red local y añádelo:

1. En el ordenador nuevo, muestra sus dígitos:
   - **Terminal:** Ejecuta `sudo cbb pair` (omite `sudo` en una terminal de administrador en Windows).
   - **App de escritorio:** Abre **CBB** y elige **Unirse a un grupo**.

   **Resultado:** El ordenador nuevo muestra un código QR y ocho dígitos, válidos durante 5 minutos.

2. En el dispositivo principal, escríbelos:
   - **Terminal:** Ejecuta `sudo cbb pair` y escribe los ocho dígitos.
   - **App de escritorio:** Haz clic en **+**, elige **Añadir un dispositivo** y escribe los ocho dígitos.

3. El dispositivo principal pregunta por el ordenador nuevo por su nombre. Confírmalo.

Si los dígitos no eran correctos, ambos ordenadores lo indican. Muestra otros nuevos en el ordenador nuevo (Intro en la terminal, **Mostrar dígitos nuevos** en la app de escritorio) y escríbelos.

**Resultado:** Ambos ordenadores confirman la unión y tus portapapeles se sincronizan automáticamente. Copia texto en un ordenador y pégalo en el otro para verificarlo (consulta [Inicio rápido: copia en uno, pega en otro](quickstart.md#4-copy-on-one-paste-on-another)).

## 3. Añade un segundo administrador y guarda segura tu hoja de recuperación

Haz **administrador** a un segundo ordenador si quieres añadir dispositivos desde él. Recibe los dígitos del dispositivo nuevo y tú confirmas ese dispositivo en el principal.

1. Consulta el nombre o el ID de dispositivo del ordenador con `cbb status`.
2. En el dispositivo principal, hazlo administrador:

   ```sh
   sudo cbb admin NAME
   ```

   Un ordenador cuyas claves viven en archivos también puede ser administrador, pero quien copie esos archivos puede actuar como ese administrador ([Claves y atestación](keys.md#admins-and-attestation)).

**Resultado:** `cbb status` muestra el segundo ordenador como administrador.

Para añadir un dispositivo desde él:

1. En el ordenador nuevo, ejecuta `sudo cbb pair`, que muestra sus dígitos.
2. En el administrador, ejecuta `sudo cbb pair` y escríbelos.
3. En el dispositivo principal, ejecuta `sudo cbb pair`. Dice quién reenvió el dispositivo nuevo y te pregunta por él. Confírmalo.

Si no quieres ir cada vez al dispositivo principal, ejecuta en él:

```sh
sudo cbb admin -alone on
```

Te pregunta una vez más por cada administrador. Después de tu sí al primer dispositivo que añade un administrador, los siguientes entran solos. Ese administrador abre la clave de todo el grupo, así que protégelo tanto como el dispositivo principal. Con `sudo cbb admin -ask NAME`, el dispositivo principal vuelve a preguntar por ese administrador, y con `sudo cbb admin -alone off`, por todos. Por un administrador cuyas claves viven en archivos pregunta siempre.

Solo el dispositivo principal quita y cambia el nombre de los dispositivos (`sudo cbb remove NAME`).

Si el dispositivo principal se pierde o se estropea alguna vez, mueve el grupo a otro ordenador del grupo usando tu hoja de recuperación:

```sh
sudo cbb recovery -leave LOST-DEVICE
```

Luego escribe la clave de recuperación de la hoja cuando te la pida (o pasa `-yubikey` si la sellaste en una YubiKey). Consulta [Si se pierde o roban un dispositivo](lost-device.md) para ver el procedimiento completo.

## Unirse desde otra red

Una [invitación a través de un hub](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation) añade un ordenador que no está en la red local. La versión posterior a la 0.6.3 [todavía no puede hacerlo](../bus-joining.md#not-built): con ella, añade el ordenador mientras esté en la red local.
