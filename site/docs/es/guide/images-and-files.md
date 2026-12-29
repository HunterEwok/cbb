<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 6c2928837595 -->
# Imágenes, archivos y texto con formato

Para cualquiera que copie algo más que texto sin formato. En esta página aprendes qué va a todos tus dispositivos, cómo enviar archivos a uno de ellos, dónde llegan y cómo cambiar los límites de tamaño.

Un texto que copias va a todos tus dispositivos, con su formato. Una imagen o un archivo va solo al dispositivo al que lo envías: el contenido grande no viaja a dispositivos que no lo necesitan. Todo está cifrado de extremo a extremo ([Cómo funciona](how-it-works.md#what-happens-when-you-copy)).

## Qué va adónde

| Contenido | Ordenadores con escritorio | Teléfonos | Ordenadores y dispositivos pequeños sin escritorio |
|---|---|---|---|
| **Texto con formato** (HTML de un navegador o una app de ofimática) | Se pega con formato (hasta 1 MiB de HTML) | Se pega como texto sin formato | Texto sin formato |
| **Una imagen o archivos que copias** | Se quedan en el dispositivo donde los copiaste | Se quedan en el teléfono | Se quedan en el dispositivo |
| **Archivos que envías a un dispositivo** | Se guardan en la carpeta `CBB` dentro de tu carpeta de descargas | Un teléfono todavía no recibe ni envía archivos | Esperan hasta que ejecutas `cbb paste -o DIR` |
| **Archivos que pegas en un dispositivo** (`cbb paste -on DEVICE FILE`) | Se pegan en la app que tiene el foco | No se aceptan | No se aceptan |

Cortar archivos en un gestor de archivos se trata como una copia: Connect Beyond Borders nunca borra los archivos originales en ningún dispositivo. Cuando el portapapeles de un ordenador de escritorio contiene a la vez texto y una imagen sin selección de archivos aparte, el texto va a tu grupo.

## Enviar y guardar desde un teléfono

Un teléfono envía textos: elige **Compartir > Connect Beyond Borders** en otra app. Todavía no envía archivos a un dispositivo ni los recibe.

## Enviar y guardar desde la línea de comandos

Ejecuta estos comandos en cualquier ordenador o dispositivo pequeño sin `sudo`. Ambos dispositivos deben estar conectados, en una misma red o mediante un [servidor propio](over-the-internet.md#a-server-of-your-own): `cbb.tools` no pasa archivos.

1. **Enviar archivos y carpetas a un dispositivo:**

   ```sh
   cbb send -on DEVICE photo.jpg notes/
   ```

   **Resultado:** El comando imprime `Delivered to DEVICE.` cuando el dispositivo ya los tiene todos, o el motivo por el que no. Si la conexión se corta un momento, la transferencia continúa donde se detuvo.

2. **Guardarlos en un dispositivo sin escritorio:**

   ```sh
   cbb paste -o ~/Downloads
   ```

   **Resultado:** `cbb` escribe los archivos que otros dispositivos han enviado aquí —o, si no hay ninguno, las imágenes o los archivos del portapapeles de este ordenador— con sus nombres (o `image.png`, `image.jpg`, `image.gif` o `clipboard.html` para datos del portapapeles) e imprime cada ruta de nivel superior que ha creado. Nunca sobrescribe archivos existentes y no hace ejecutable nada.

3. **Enviar un texto con formato al grupo:**

   ```sh
   cbb copy -type html -text "Hello" hello.html
   ```

## Cambiar los límites de tamaño

El dispositivo que recibe los archivos decide: 100 MiB de una vez por defecto, de 1 MiB a 1 GiB.

```sh
cbb config
```

Esto muestra el límite. Para cambiarlo, por ejemplo a 250 MiB:

```sh
cbb config max-copy 250MiB
```

**Resultado:** El dispositivo aplica el nuevo límite de inmediato. Quien envíe más recibe el aviso de que los archivos son demasiado grandes para este dispositivo.

Para consultar todos los límites de tamaño y de partes de una copia (incluido el límite de 10 000 archivos de una vez), consulta [Límites y duraciones](../reference/limits.md#copies).

## Seguridad

- **Almacenamiento temporal privado:** En ordenadores de escritorio, el agente del portapapeles descomprime los archivos recibidos en una carpeta privada dentro de tu caché de usuario (`~/.cache/cbb/received` en Linux y FreeBSD, `~/Library/Caches/cbb/received` en macOS, `%LocalAppData%\cbb\received` en Windows), legible solo por tu usuario, y borra las carpetas de copias anteriores 10 minutos después de que llegue una copia más nueva.
- **Avisos de descarga:** Los archivos recibidos nunca se marcan como ejecutables. macOS añade el atributo `com.apple.quarantine` y Windows añade la Marca de la Web (`Zone.Identifier`) para que el sistema operativo avise antes de abrir un programa recibido.
- **Nombres de archivo seguros:** Connect Beyond Borders sanea los nombres de archivo entre sistemas operativos y omite los enlaces simbólicos y los archivos especiales dentro de las carpetas copiadas.
- **Textos ocultos:** Nunca se lee el formato de una contraseña ni de otro texto oculto; viaja solo como texto sin formato.
- **Caché del servicio:** El servicio en segundo plano guarda los archivos en camino cifrados en su directorio de estado, bajo una clave que solo está en memoria. Los elimina en cuanto se guardan y en cada reinicio.
