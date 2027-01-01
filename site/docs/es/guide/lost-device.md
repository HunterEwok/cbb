<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: b01a490cdabb -->
# Si se pierde o roban un dispositivo

Para cualquiera cuyo teléfono, ordenador u otro dispositivo del grupo se haya perdido o haya sido robado. En esta página quitas el dispositivo perdido, mueves el grupo a un nuevo dispositivo principal si has perdido el dispositivo principal y desactivas funciones remotas en tus demás dispositivos.

Quita un dispositivo desaparecido en cuanto notes que falta. Tus demás dispositivos permanecen en el grupo y siguen sincronizando sin necesidad de volver a emparejarlos.

## 1. Quita el dispositivo perdido

Solo el **dispositivo principal** del grupo quita dispositivos, incluido un administrador. Los demás rechazan entonces sus conexiones y no le dan más copias. Nadie puede quitar el dispositivo principal: si es el que has perdido, pasa a la [sección 2](#2-if-it-was-the-main-device-move-the-group).

- **Si el dispositivo principal es un teléfono:**
  1. Abre **CBB** y toca el dispositivo perdido en **Inicio**.
  2. Toca **Quitar** y confirma con tu cara, huella, código o (en un dispositivo principal con Aurora OS 5) tu PIN de administrador.
- **Si es un ordenador (terminal):**

  ```sh
  sudo cbb remove NAME
  ```

  Sustituye `NAME` por el nombre del dispositivo o el ID del dispositivo que muestra `cbb status` (omite `sudo` en una terminal de administrador en Windows). Si has perdido varios dispositivos, nómbralos todos en este mismo comando.
- **Si es un ordenador (app para Mac o app de la bandeja):** Abre el panel de detalles del dispositivo perdido, haz clic en **Quitar** y confirma.

La eliminación cuenta de inmediato, aunque no haya ningún otro dispositivo encendido.

**Resultado:** Todos los dispositivos conectados rechazan el dispositivo quitado de inmediato, y los dispositivos desconectados lo rechazan en cuanto vuelven a conectarse. Un dispositivo quitado solo puede volver a unirse emparejándose de nuevo como un dispositivo nuevo.

## 2. Si era el dispositivo principal: mueve el grupo

El **dispositivo principal** guarda la clave principal del grupo. Si el dispositivo principal se pierde o se estropea, mueve el grupo a otro dispositivo usando la **clave de recuperación** de tu grupo: la hoja de recuperación impresa o la YubiKey que guardaste cuando creaste el grupo. También puede hacerse cargo del grupo un dispositivo que no esté en ningún grupo, como un teléfono nuevo: para eso, un teléfono o un ordenador del grupo tiene que estar encendido en la misma red local.

El traslado da al grupo una clave de recuperación nueva: guárdala en un lugar seguro. Destruye la usada en cuanto CBB indique un dispositivo que tenga la nueva copia del grupo: hasta entonces todavía puede mover el grupo, y quien la encuentre podría actuar como tu dispositivo principal. En un ordenador lo hace `sudo cbb recovery -destroy`: borra la clave de la YubiKey o pregunta si la hoja está destruida.

Después del traslado, mira la lista de dispositivos. Si aparece un dispositivo que quitaste antes, quítalo otra vez.

Si también se pierde el nuevo dispositivo principal antes de que CBB indique un dispositivo con la nueva copia del grupo, necesitas las dos claves de recuperación: la que usaste para mover el grupo y la que te dio ese traslado. Usa un dispositivo que estuviera apagado o en otro lugar durante ese traslado, o uno nuevo; `cbb recovery` pide la segunda clave, y las apps de iPhone, iPad y Mac la aceptan debajo de la lista de dispositivos (**Añadir una clave anterior**). Hay que volver a añadir los dispositivos que añadió el dispositivo principal perdido.

Para ver qué teléfonos y ordenadores tienen la copia más reciente del grupo, necesaria para el traslado, ejecuta `cbb group-copy` en el dispositivo principal si es un ordenador.

Nadie puede mover el grupo sin la clave de recuperación, ni siquiera un administrador. Si no tienes la clave de recuperación, no puedes mover el grupo: abandona el grupo antiguo en cada dispositivo que te quede (`sudo cbb leave` o **Abandonar el grupo** en la app), crea un grupo nuevo y vuelve a emparejar tus dispositivos.

### Mover el grupo a un teléfono del grupo

1. En otro teléfono que ya esté en tu grupo, abre **CBB** y ve a **Ajustes > Mover el grupo a este dispositivo**.
2. Proporciona la clave de recuperación:
   - **Hoja de recuperación:** Escanea el código QR de la hoja o escribe su texto.
   - **YubiKey:** Acerca la YubiKey al teléfono (NFC) o conéctala al puerto USB-C (en Aurora OS, solo por USB-C), introduce su PIN y toca la YubiKey cuando te lo pida.
3. Revisa la lista de dispositivos del grupo y desmarca el dispositivo principal perdido (y cualquier otro dispositivo que quieras excluir). Toca **Continuar**.
4. Guarda la nueva clave de recuperación del grupo: **Escribir en una hoja** o **Escribir en la YubiKey**. Después confirma con tu cara, huella o código.

En un Mac los pasos son los mismos: **Ajustes > Mover el grupo a este dispositivo**. En un iPhone, iPad o Mac que no está en ningún grupo, elige **Restaurar un grupo** en la pantalla de inicio. Por ahora, las apps de Android, HarmonyOS y Aurora OS se detienen después del paso 3 y nada cambia en el grupo: mueve el grupo a un iPhone, un iPad o un ordenador.

**Resultado:** Este teléfono pasa a ser de inmediato el dispositivo principal del grupo con una clave principal nueva. Cada dispositivo marcado sigue en el grupo y sigue al nuevo dispositivo principal en cuanto se conecta; cada dispositivo sin marcar queda excluido y el grupo lo rechaza.

### Mover el grupo a un ordenador

1. En otro ordenador, de tu grupo o de ninguno, abre una terminal (como administrador en Windows) y ejecuta:
   - **Con la hoja de recuperación:**

     ```sh
     sudo cbb recovery -leave LOST-DEVICE
     ```

   - **Con una YubiKey** (requiere `pcscd` en Linux y FreeBSD):

     ```sh
     sudo cbb recovery -yubikey -leave LOST-DEVICE
     ```

   Repite `-leave NAME` por cada dispositivo que quieras excluir.
2. Si el ordenador no tiene chip de seguridad, `cbb` pregunta si la clave principal del grupo puede guardarse en un archivo. Quien copie ese archivo puede actuar como tu dispositivo principal, así que acepta solo en un ordenador en el que confíes.
3. Escribe la clave de recuperación de la hoja, o introduce el PIN de la YubiKey y tócala cuando parpadee.
4. Revisa quién se queda y quién sale, y confirma. La lista marca el antiguo dispositivo principal.
5. Imprime o anota la nueva clave de recuperación y confirma que la guardaste. Con `-yubikey`, la clave nueva va a la YubiKey en lugar de a la hoja.

**Resultado:** El ordenador es el nuevo dispositivo principal del grupo. Cada dispositivo de la lista se queda y lo sigue en cuanto se conecta, y cada dispositivo excluido es rechazado. Hasta el último paso no cambia nada, así que puedes parar en cualquier momento.

## 3. Desactiva funciones remotas si hace falta

Quitar el dispositivo perdido le impide actuar en tu grupo. Si no puedes quitarlo enseguida, o quieres proteger de inmediato tus demás dispositivos, desactiva estas funciones desde otro dispositivo del grupo:

| Función | Comando en un ordenador administrador | En la app de un teléfono administrador |
|---|---|---|
| [Pegado remoto](remote-paste.md) | `sudo cbb paste-receive off -on DEVICE` (o `-all`) | Abre la página del dispositivo y desactiva el pegado remoto |
| [Acciones rápidas](quick-actions.md) | `sudo cbb action off -on DEVICE` (o `-all`) | Abre la página del dispositivo y toca **Desactivar todo** |
| [Sincronizar por internet](over-the-internet.md) | `sudo cbb global off -on DEVICE` | Abre la página del dispositivo y desactiva la sincronización por internet |

**Resultado:** Los dispositivos afectados desactivan esas funciones de inmediato. Solo el propio usuario de cada dispositivo puede volver a activarlas localmente.

## A qué puede acceder un ladrón

Lo que puede obtener alguien que robe tu dispositivo depende de dónde guarde ese dispositivo sus claves (consulta [Claves y atestación](keys.md)):

- **Claves en hardware** (teléfonos con chip de seguridad, Mac con Apple silicon o chip T2, y PC Linux o Windows con TPM 2.0): Las claves no se pueden copiar fuera del dispositivo. En los teléfonos, la clave principal solo firma tras tu cara, huella, código o (en Aurora OS 5) tu PIN de administrador.
- **Claves en archivos** (Mac con Intel sin chip T2, PC Linux y Windows sin TPM, FreeBSD, dispositivos pequeños, teléfonos con Aurora OS 4 y Sailfish OS, e instalaciones sin root en Linux): Cualquiera que pueda leer el disco puede copiar los archivos de clave y hacerse pasar por ese dispositivo hasta que lo quites. Mantén activado el cifrado completo del disco (FileVault, BitLocker o LUKS).

Connect Beyond Borders no guarda historial del portapapeles. Las copias ordinarias caducan tras la duración de copia del grupo (5 minutos por defecto), y los textos ocultos, como las contraseñas, tras 60 segundos por defecto.
