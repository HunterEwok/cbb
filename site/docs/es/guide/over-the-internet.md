<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 731429d70a22 -->
# Por internet

Para cualquiera que quiera que sus dispositivos sigan sincronizando fuera de su red local. En esta página activas **Internet** en tus dispositivos y eliges el servidor en el que se encuentran.

> Con la versión 0.6.3 un grupo sale a internet de otra manera, y esa versión no puede conectarse con la versión de esta página. Sus pasos están en [su propia guía](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/README.md).

En la red local, tus dispositivos se conectan directamente. Por internet, se encuentran en un **servidor**: transmite lo que tus dispositivos se envían entre sí y lo guarda hasta una hora para un dispositivo en reposo. El servidor no puede leer nada de eso. Consulta [Cómo funciona](how-it-works.md#over-the-internet-the-server) y [Privacidad: quién ve qué](privacy.md).

## 1. Actívalo en cada dispositivo

Cada dispositivo tiene su propio interruptor, y solo su propio usuario lo activa. Un dispositivo que se une a tu grupo ya lo tiene activado; actívalo en el dispositivo donde creaste el grupo y donde lo hayas desactivado. No hace falta configurar nada más.

- **Teléfonos:** Abre **CBB** y activa **Internet** (el globo) desde **Inicio**. Un teléfono sincroniza por internet mientras su app puede ejecutarse: en Android también en segundo plano, en los demás teléfonos mientras la app está abierta.
- **App para Mac y app de la bandeja:** Activa **Internet**.
- **Terminal:** Ejecuta `sudo cbb global on`. En Windows, ejecuta `cbb global on` en una terminal de administrador. En un router OpenWrt ya eres `root`, así que omite `sudo`.

Activa **Internet** mientras tus dispositivos están juntos en la red local: ahí se indican entre sí dónde se les puede alcanzar. Dos dispositivos que no se hayan encontrado ahí desde entonces se encuentran de una de estas maneras:

- **El dispositivo principal se lo dice.** Cada vez que haces un cambio en el grupo allí, por ejemplo al añadir un dispositivo, todos los dispositivos se enteran de dónde están los que ya usan internet. Después de eso, los dos no necesitan ni el dispositivo principal ni la red local.
- **Uno de ellos activó Internet más tarde.** Encuentra al otro al instante, si el grupo ya sabía dónde está. Si ambos lo activaron después del último cambio del grupo, se encuentran tras el siguiente.

Un dispositivo que estaba apagado o en reposo mientras otro se unía se entera del nuevo por el dispositivo principal, así que ese tiene que estar encendido una vez.

## 2. Compruébalo

1. Ejecuta esto en un ordenador. Indica si la sincronización por internet está activada, qué servidor tiene tu grupo, si este dispositivo está conectado a él y cualquier error:

   ```sh
   cbb global
   ```

2. Desactiva el Wi-Fi en un teléfono, para que use datos móviles, y copia una línea de texto.

   **Resultado:** El texto llega a tus otros dispositivos.

Si no es así, consulta [Solución de problemas: sincronización por internet](troubleshooting.md#sync-over-the-internet).

## Qué servidor

Un grupo usa un solo servidor, y todos sus dispositivos usan el mismo. Hay dos tipos, y ambos hacen lo mismo:

| | `cbb.tools` | Un servidor propio |
|---|---|---|
| Quién lo mantiene | El proyecto | Tú |
| Tu grupo lo tiene | Desde el principio | En cuanto das al grupo su enlace |
| Textos, pegados remotos y acciones rápidas | Sí | Sí |
| Imágenes y archivos | No | Sí |
| El texto más largo que espera a un dispositivo en reposo | Unos 64 KB | Unos 128 KB |
| Puede leer tus copias | No | No |

## Un servidor propio

Configura uno cuando quieras enviar imágenes y archivos por internet, o cuando no quieras el servidor de otra persona de por medio. Necesita un ordenador, un router o una máquina alquilada que esté siempre encendida, ejecute Linux, macOS, FreeBSD u OpenWrt y sea accesible desde internet. No tiene por qué ser un dispositivo de tu grupo.

1. Instala el servidor e imprime su enlace: [Un servidor propio](../admin/server.md) tiene los pasos.
2. En el dispositivo principal de tu grupo, ejecuta este comando, pega el enlace y confirma:

   ```sh
   sudo cbb global server -
   ```

   **Resultado:** El comando prueba primero el servidor. Después todos los dispositivos del grupo pasan a él por sí solos.

3. Si un ordenador con Linux o Windows dice que su sistema no le deja llegar al servidor nuevo, ejecuta `sudo cbb global allow` en él. En Windows, usa una terminal de administrador, sin `sudo`.

Qué conviene saber:

- **El enlace es un secreto.** Quien lo tenga puede usar el espacio de tu servidor, pero no lee nada allí.
- **Cuando tu servidor está apagado,** tus dispositivos sincronizan solo en la red local, y cada uno dice que el servidor no responde. No pasan a `cbb.tools` por sí solos.
- **Dentro de tu casa,** la dirección pública del servidor puede no funcionar: algunos routers no devuelven una conexión hacia dentro. Los dispositivos en la misma red no necesitan el servidor.
- **Un dispositivo principal que es un teléfono** todavía no puede aceptar el enlace.
- **Volver a `cbb.tools`:** Ejecuta `sudo cbb global server default` en el dispositivo principal.

## Qué pasa por el servidor

Los textos, los pegados remotos y las acciones rápidas pasan por el servidor igual que en la red local. Un dispositivo en reposo recibe una copia cuando despierta, siempre que la copia siga vigente. Una acción rápida o un pegado remoto solo espera 10 segundos.

Las imágenes y los archivos solo pasan por un servidor propio, y solo mientras ambos dispositivos están encendidos. Con `cbb.tools`, lleva ambos dispositivos a una misma red.

## Un ordenador que no está en la red local: una invitación

Un dispositivo nuevo suele unirse en la red local del dispositivo principal. Cuando está en otro sitio, tanto un teléfono como un ordenador, el dispositivo principal lo invita. **Internet** tiene que estar activado allí.

1. En el dispositivo principal, crea una invitación:

   - **Teléfono:** toca **+**, y luego **Enviar una invitación**. En Aurora OS está en el menú desplegable superior.
   - **App para Mac y app de la bandeja:** abre **Añadir un dispositivo**, y luego **Enviar una invitación**.
   - **Terminal:** ejecuta `sudo cbb invite`. Escribe la invitación en el archivo `cbb.cbbinvite` y espera; déjalo abierto.

2. Envía el código QR, el texto o el archivo a quien tiene el dispositivo nuevo, por una vía que solo lea esa persona.
3. En el dispositivo nuevo, abre la invitación:

   - **Teléfono:** elige **Unirse con una invitación** y escanea su código QR o pega su texto. En iPhone y Android también puedes abrir su archivo.
   - **App para Mac y app de la bandeja:** elige **Unirse con una invitación** y pega su texto. La app para Mac también abre su archivo.
   - **Terminal:** ejecuta `sudo cbb pair -invite cbb.cbbinvite`.

   **Resultado:** El dispositivo nuevo muestra una huella, seis grupos de cinco dígitos.

4. El dispositivo principal pregunta por el nuevo y también muestra una huella. Compara las dos, por ejemplo por teléfono, y di que sí solo cuando todos los dígitos sean iguales.

   **Resultado:** El dispositivo nuevo está en el grupo y sincroniza por internet.

Qué conviene saber:

- **Una invitación es un secreto,** válida para un dispositivo y durante una hora. `cbb invite -for 24h` crea una para un día. Si tu grupo tiene un servidor propio, la invitación lleva dentro su ruta secreta.
- **Cuando dices que no,** o llegó antes otro dispositivo con la invitación, se termina. Crea una nueva.
- **El dispositivo principal puede entrar en reposo** mientras tanto. El dispositivo nuevo vuelve a intentarlo por sí solo, cada vez menos a menudo, hasta una vez por hora. Mantén abierta su pantalla o su comando.
- **Cuando el dispositivo principal se reinicia** o cierras la invitación allí, se termina.

## Desactivarlo

Desactiva **Internet** en la app, o ejecuta `sudo cbb global off`. Entonces el dispositivo sincroniza solo en la red local. Tus demás dispositivos conservan sus propios interruptores.
