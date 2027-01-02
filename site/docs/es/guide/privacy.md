<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 9af026f22474 -->
# Privacidad: quién ve qué

Para cualquiera que quiera saber qué datos salen de sus dispositivos, qué puede observar cada servidor y plataforma y cómo limitar o desactivar cada exposición.

Connect Beyond Borders funciona sin cuenta y sin ningún dato personal, y todo lo que tus dispositivos se envían entre sí va cifrado de extremo a extremo. No hay almacenamiento del portapapeles en la nube ni telemetría de análisis. Cuando tus dispositivos se conectan por internet a través de nuestros servidores, esos servidores solo ven tu dirección IP, la hora y el tamaño de tu tráfico y nombres aleatorios de buzones. Si activas las notificaciones, nuestro servicio push recibe además el token push de tu teléfono; si nos envías informes de fallos, cada uno lleva la versión de la app, el modelo del dispositivo y un registro anonimizado. La tabla siguiente enumera cada caso.

## Qué pasa con tus copias

Cada copia se cifra de extremo a extremo antes de salir del dispositivo donde la copiaste, por separado para cada uno de los demás dispositivos de tu grupo. El Ciphered Private Bus lo hace con claves actuales y poscuánticas, y demuestra a cada dispositivo qué dispositivo envió la copia. En la red local también viaja dentro de una conexión **TLS 1.3**.

Ningún servidor, red, proveedor de internet ni dispositivo intermedio sin una clave lectora puede leer, alterar ni falsificar una copia. Un dispositivo quitado no recibe copias futuras. Un dispositivo que se unió, o que se inició, después de que copiaras algo no recibe esa copia.

## Qué ve el servidor intermedio

Tus dispositivos se envían las copias directamente entre sí. Cuando eso no es posible, pasan por el [servidor](over-the-internet.md) de tu grupo: `cbb.tools`, o uno propio. Transmite paquetes sellados o los guarda para un dispositivo en reposo hasta que la copia caduca. Ve:

- **La dirección** de cada dispositivo que se conecta y cuándo está conectado.
- **Cuántos paquetes** recibe un buzón, cuándo y cuánto tiempo pueden permanecer allí. Todos los paquetes tienen el mismo tamaño y el número se redondea hacia arriba a 1, 2, 4 y así sucesivamente hasta 64, de modo que una palabra corta y una contraseña tienen el mismo aspecto.
- **Qué buzones van juntos.** Puede deducirlo por las direcciones y los momentos.

No se le indica qué dispositivo envió algo, ni si es un texto, un texto oculto, un archivo o un comando, y nunca ve nada del contenido. Por el momento y la cantidad puede suponerlo: una larga serie de paquetes parece un archivo.

El servidor no guarda ningún registro de todo eso, y `cbb.tools` ejecuta el mismo programa que un servidor propio.

## Excepciones opcionales

Algunas funciones usan canales fuera del sello de extremo a extremo de Connect Beyond Borders. Cada una requiere tu elección explícita:

- **Mando de televisor Roku (`cbb remote add -roku -consent`):** El protocolo External Control Protocol de Roku usa HTTP sin cifrar en la red local. No envíes contraseñas a un Roku ([Teclados y televisores](keyboards-and-tvs.md#a-computer-as-the-tvs-remote)).
- **Relojes emparejados (Apple Watch, Wear OS, reloj HarmonyOS):** Un reloj se comunica con su teléfono emparejado a través del canal cifrado propio del sistema operativo entre teléfono y reloj (WatchConnectivity, Wearable Data Layer o Wear Engine) y muestra el estado de los dispositivos, eventos e interruptores en lugar del contenido de tu portapapeles. Un Apple Watch es un dispositivo de tu grupo: mientras su app está abierta recibe las copias del grupo, cifradas de extremo a extremo, pero no las muestra ni las guarda en su disco. Cuando su iPhone no está al alcance, se conecta por sí mismo al servidor de tu grupo.
- **Teclados Bluetooth y USB:** El texto escrito mediante un teclado de teléfono, ordenador Linux o Arduino Nano ESP32 viaja por Bluetooth o USB directamente al dispositivo de destino emparejado.

## Todos los que están fuera de tu grupo

Cuando la sincronización por internet está desactivada, el servicio en segundo plano se comunica solo en la red local. Cuando la sincronización por internet está activada, el servicio se comunica solo con tu red local y con el servidor de tu grupo (aplicado en el código en todos los sistemas operativos y mediante reglas de cortafuegos/aislamiento del sistema en Linux y Windows).

La tabla siguiente enumera a todos los actores ajenos a tu grupo que pueden observar algún tráfico o metadato:

| Actor | Qué puede ver | Cómo evitarlo o limitarlo |
|---|---|---|
| **Otros dispositivos en la red local** | Anuncios mDNS que muestran que hay dispositivos ejecutando Connect Beyond Borders, y su puerto, con un nombre aleatorio que cambia en cada inicio; qué direcciones IP locales se conectan y cuántos datos se mueven. Nunca nombres de dispositivos ni contenido del portapapeles | Los ordenadores solo se anuncian en redes de confianza; en redes Wi-Fi desconocidas solo preguntan si tus dispositivos están cerca |
| **Otras redes** (cafetería, hotel, operador móvil, proveedor de internet) | Una conexión HTTPS cifrada (TLS 1.3) al servidor de tu grupo: su dirección y puerto, los momentos y el volumen de tráfico. Puede distinguirse de la de un navegador ([Redes que bloquean las conexiones](blocked-networks.md)) | Usa una VPN del sistema en tu dispositivo para ocultar destinos y momentos |
| **Servicio de notificaciones push del proyecto** (`cbb.tools`) | El token push del teléfono (en HarmonyOS, también su idioma), la dirección IP del dispositivo que lo despierta, cuándo y si el teléfono muestra una notificación. La solicitud no contiene nada de tus copias ni nombra tu grupo ni ningún dispositivo, y el servicio no guarda ninguna lista de teléfonos | Desactivado hasta que actives **Notificaciones push** (iPhone) o **Avisarme cuando la app esté cerrada** (Android, HarmonyOS) en **Ajustes** del teléfono |
| **Plataformas push de teléfonos** (Apple APNs, Google FCM, Huawei Push Kit o tu distribuidor de UnifiedPush como ntfy) | Que se envió una notificación push a Connect Beyond Borders en tu teléfono y cuándo. No contiene nada de tus copias ni de tu grupo | Desactivado hasta que actives **Notificaciones push** (iPhone) o **Avisarme cuando la app esté cerrada** (Android, HarmonyOS) en **Ajustes** del teléfono; o usa la compilación F-Droid de Android con tu propio servidor UnifiedPush en lugar de Google FCM |
| **Servidores de actualizaciones** (GitHub Releases, `raw.githubusercontent.com`, `dl.cbb.tools` y `cbb.tools/openwrt` para el repositorio de OpenWrt) | Tu dirección IP y que comprobaste o descargaste una versión de Connect Beyond Borders; nada sobre tu grupo ni tus copias. La app de F-Droid lee la clave pública del servicio push en `dl.cbb.tools`, como mucho una vez al día, mientras **Avisarme cuando la app esté cerrada** está activado | Desactiva las actualizaciones automáticas (`sudo cbb update -auto off`, o en Android en **Ajustes > Acerca de**), o apunta las actualizaciones a tu propio espejo HTTPS (`sudo cbb update -mirror https://...`) |
| **Espejo de atestación del proyecto** (`cbb.tools`) | Tu dirección IP cuando el dispositivo principal descarga la copia diaria firmada de la lista de Google de claves de atestación de Android revocadas (`https://cbb.tools/attest/`) | Se sirven los mismos archivos públicos a todo el mundo; el espejo evita contactar directamente con Google |
| **Receptor de informes de fallos del proyecto** (`https://bug.cbb.tools/`) | Un informe solo se envía tras un fallo **y** tras tu **Permitir** (o **Permitir siempre**): tu dirección IP, versión de la app, huella del fallo y un informe sellado para el robot del mantenedor. El informe contiene el tipo, el código y el lugar del error en el código, la versión y la compilación de la app, el sistema y su versión, el modelo del dispositivo y el tipo de procesador, el día y el registro reciente de la app, anonimizado. Nunca contiene texto del portapapeles, archivos, claves, códigos de emparejamiento, nombres de dispositivos ni direcciones IP, y puedes leerlo en **Detalles técnicos** antes de permitirlo. El mantenedor puede enviar los informes abiertos a un servicio de IA para resumirlos, solo a uno que no entrene con ellos | Toca **Cancelar** en el aviso de fallo; no se envía nada sin tu consentimiento |
| **Tiendas de apps y gestores de paquetes** (Apple App Store / TestFlight, Google Play, F-Droid, Homebrew, winget) | Que instalaste o actualizaste Connect Beyond Borders, como con cualquier app de esa tienda | Instala archivos firmados de la versión o APK directamente desde GitHub Releases |
| **Estadísticas del sitio web** (`cbb.tools`) | Visitas de páginas cuando navegas por `cbb.tools` en un navegador web, contadas por una instancia propia de GoatCounter sin cookies y sin compartir datos con terceros | Las apps y el servicio en segundo plano nunca cargan páginas del sitio web ni estadísticas |

Los registros permanecen locales en cada dispositivo. Activar los detalles de error (`CBB_DEBUG=1` o **Mostrar detalles de los errores** en los ajustes de la app) añade los detalles subyacentes del error localmente y nunca los envía a ningún sitio automáticamente.

## Más detalle

- Qué guarda un servidor: [El servidor con buzones](../mailbox.md).
- Qué ven el reenviador y el relé ciego de la versión 0.6.3: [su propia página](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/privacy.md).
- Amenazas frente a las que protege y riesgos residuales: [Modelo de amenazas](../threat-model.md).
