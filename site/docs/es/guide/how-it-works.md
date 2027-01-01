<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 8b9bbf46c003 -->
# Cómo funciona

Para cualquiera que quiera entender qué ocurre con lo que copia y cómo conecta Connect Beyond Borders sus dispositivos. Connect Beyond Borders comparte un único portapapeles entre tus propios dispositivos sin cuenta y sin una nube que guarde tus copias.

Lo que el código de `main` todavía no puede hacer está en [Sobre el bus](../bus.md#not-built).

Para los pasos de configuración, consulta [Inicio rápido](quickstart.md). Para los detalles técnicos y el formato de transmisión, consulta [Diseño](../design.md) y [Protocolo](../protocol.md).

## Qué ocurre cuando copias

Cuando copias un texto en un dispositivo, Connect Beyond Borders cifra la copia para tus otros dispositivos y la envía por la red local. Por internet pasa por un servidor que no puede leerla.

La forma en que cada dispositivo envía y recibe copias depende de lo que permite su sistema operativo:

- **Ordenadores y dispositivos pequeños**: al copiar, la copia se envía automáticamente a tu grupo, y las copias entrantes pasan automáticamente a tu portapapeles mientras **Sincronizar** está activado.
- **Teléfonos Android**: la app recibe copias automáticamente en segundo plano. Para enviar copias, puedes activar su servicio de accesibilidad para el envío automático o tocar el botón de sincronización de la app.
- **iPhone y teléfonos con Aurora OS y HarmonyOS**: los sistemas operativos móviles restringen el acceso al portapapeles en segundo plano. Mientras la app está abierta en pantalla, escucha automáticamente igual que un ordenador. Cuando usas el botón o gesto de sincronización (como el botón de Acción o Tocar atrás en un iPhone), el teléfono intercambia su portapapeles con la última copia del grupo. Si el portapapeles de tu teléfono está vacío, recibe la copia del grupo sin sobrescribirla.

Connect Beyond Borders protege cada copia por capas:

- **Cifrado de extremo a extremo**: antes de que una copia salga del dispositivo donde la copiaste, ese dispositivo la cifra (la sella) únicamente para los dispositivos de tu grupo que leen copias y la firma con su propia clave. La copia sellada viaja dentro de una conexión cifrada (TLS 1.3) en la que ambos dispositivos verifican sus respectivas claves. Un servidor en el camino no puede leer, alterar ni falsificar una copia.
- **Texto, imágenes y archivos**: un texto que copias va a todos los dispositivos de tu grupo que están encendidos. Las imágenes y los archivos se quedan donde los copiaste hasta que los envías a un dispositivo, por ejemplo con `cbb send -on DEVICE FILE`. Consulta [Imágenes, archivos y texto con formato](images-and-files.md) y [Límites y duraciones](../reference/limits.md#copies).
- **Contraseñas y otros textos ocultos**: Connect Beyond Borders omite los elementos que un gestor de contraseñas marca como secretos. Un texto que envías como oculto no se muestra en ninguna pantalla, caduca tras una duración corta (60 segundos por defecto) y se borra de los portapapeles al acabarse su tiempo. En un teléfono, **Enviar como secreto** en el menú **Compartir**, o en el menú que aparece al mantener pulsado el icono de la app, envía un texto como secreto.
- **Sin historial del portapapeles**: Connect Beyond Borders no guarda historial de copias anteriores. Cada copia lleva una duración válida para todo el grupo (5 minutos por defecto para copias normales y 60 segundos para textos ocultos). Una vez pasado ese tiempo, los dispositivos dejan de escribir esa copia en los portapapeles.
- **Pausar la sincronización**: cada dispositivo tiene un interruptor **Sincronizar**. Desactivar **Sincronizar** mantiene tu portapapeles privado en ese dispositivo mientras sigue conectado al grupo. Otro dispositivo también puede silenciar un dispositivo cuyo portapapeles se comporte de forma anómala.

## El grupo

Tus dispositivos forman un **grupo** que comparte un único portapapeles. Cada dispositivo guarda una copia de los registros firmados de dispositivos del grupo, que enumeran todos los dispositivos del grupo, su función y los dispositivos quitados. Como cada dispositivo verifica por sí mismo esos registros firmados, ningún servidor decide quién está en tu grupo.

Un grupo pertenece a una sola persona. Dos personas que quieran portapapeles separados crean dos grupos.

Solo los dispositivos que admites con un código de emparejamiento o un código QR pueden unirse a tu grupo. Si pierdes un dispositivo, quítalo en el dispositivo principal y todos los demás dispositivos lo rechazan. Consulta [Si se pierde un dispositivo](lost-device.md).

Cada dispositivo tiene una función en el grupo:

| Función | Qué dispositivos | Qué hace |
|---|---|---|
| **Dispositivo principal** (llamado *root* en las herramientas de línea de comandos) | El teléfono que crea el grupo, o un ordenador cuando funcionas [sin la app](without-app.md) | Guarda la clave principal del grupo, añade y quita dispositivos, elige administradores y fija las reglas del grupo |
| **Administrador** | Otro teléfono o un ordenador elegido por el dispositivo principal | Un ordenador empieza a añadir un dispositivo con `cbb pair`: recibe el código del nuevo y tú [lo confirmas en el dispositivo principal](without-app.md#3-add-a-second-admin-and-keep-your-recovery-sheet-safe). Envía acciones como el [pegado remoto](remote-paste.md). No quita, renombra ni invita a nadie |
| **Miembro** | Cada ordenador, teléfono y dispositivo pequeño (como un router o una Raspberry Pi; consulta [dispositivos pequeños](../../member/README.md)) | Sincroniza el portapapeles |
| **Miembro sin root** | Un ordenador Linux instalado sin permisos de administrador (`sudo`) | Sincroniza como cualquier miembro, pero no puede ser el dispositivo principal ni un administrador ([miembros sin root](#rootless-members)) |

El [servidor](#over-the-internet-the-server) donde se encuentran tus dispositivos por internet no tiene ninguna función en el grupo. No es un dispositivo suyo y no recibe copias.

Un Apple Watch, un reloj Wear OS o un reloj HarmonyOS emparejado funciona a través de su teléfono para mostrar los dispositivos del grupo y activar o desactivar la sincronización por internet; consulta [Las apps](apps.md).

El lugar donde un dispositivo guarda sus claves determina qué puede llevarse un ladrón si roba el dispositivo:

- **Los teléfonos** crean sus claves dentro de hardware de seguridad —el Secure Enclave en un iPhone, Android Keystore (StrongBox o TEE), el elemento seguro en Aurora OS o HUKS en HarmonyOS—, donde permanecen las claves. Firmar un cambio del grupo en el dispositivo principal pide tu cara, huella, código o (en Aurora OS) el PIN propio de la app; la sincronización diaria funciona sin preguntar.
- **Los ordenadores** guardan su clave de miembro en hardware cuando está disponible: el Secure Enclave en los Mac con chip de Apple o chip T2, y el chip de seguridad por hardware (TPM) en los PC con Linux y Windows; un ordenador que sea el dispositivo principal también guarda ahí su clave principal. Los ordenadores sin ese hardware y los dispositivos pequeños guardan las claves en archivos que solo Connect Beyond Borders puede leer.

Para conocer todos los detalles sobre el almacenamiento y la verificación de claves, consulta [Claves y atestación](keys.md).

### Miembros sin root

Una instalación normal en Linux pide permisos de administrador (`sudo`) una vez para que Connect Beyond Borders pueda ejecutarse bajo su propia cuenta del sistema en un entorno aislado estricto. Esa separación impide que tu navegador, tus juegos y otros programas lean las claves de tu dispositivo.

En un ordenador Linux donde no tienes `sudo` (como un ordenador del trabajo), una instalación sin root se ejecuta bajo tu propia cuenta de usuario. Sincroniza como cualquier miembro, pero cualquier programa que ejecutes puede copiar sus archivos de claves y hacerse pasar por ese dispositivo. Por ese motivo, un miembro sin root nunca puede ser el dispositivo principal ni un administrador. La lista de dispositivos lo etiqueta como **Miembro, sin root**.

Una Steam Deck admite la instalación normal porque su usuario tiene `sudo`; consulta [Instalación en SteamOS](install.md#steamos-steam-deck).

## Dos tipos de grupo

Un grupo puede incluir al menos un ordenador o dispositivo pequeño, o estar formado solo por teléfonos. Ambas configuraciones funcionan, y puedes añadir un ordenador a un grupo de solo teléfonos en cualquier momento.

| | Con un ordenador o dispositivo pequeño | Solo teléfonos |
|---|---|---|
| Dispositivo principal | Un teléfono (en su hardware de seguridad) o un ordenador [sin la app](without-app.md) | Un teléfono (en su hardware de seguridad) |
| Sincronización en la red local | Conexiones cifradas directas | Conexiones cifradas directas mientras las apps están abiertas |
| Sincronización por internet | Sí | Mientras las apps puedan ejecutarse: un teléfono en reposo recibe una copia si despierta a tiempo |

Un teléfono acepta conexiones solo mientras su app está en pantalla, porque los sistemas operativos móviles no permiten que las apps las esperen en segundo plano. Los ordenadores y los dispositivos pequeños siempre lo hacen.

Añadir un ordenador que permanezca encendido, como un sobremesa, un servidor doméstico, un router o una Raspberry Pi, te da un dispositivo que siempre está ahí para sincronizar.

## En la red local

En la red local, tus dispositivos se encuentran automáticamente mediante el descubrimiento de red local (mDNS) y se conectan directamente por conexiones cifradas TLS 1.3. Nada sale de tu red y no hay ningún servidor entre tus dispositivos. Puedes apagar cualquier dispositivo mientras los demás siguen sincronizando.

![En la red local, un teléfono, un portátil, un sobremesa y una Raspberry Pi se conectan directamente entre sí mediante conexiones cifradas encontradas por mDNS, sin ningún servidor entre ellos](../images/at-home.svg)

**Redes locales conocidas**: los ordenadores recuerdan las redes locales en las que coinciden con tu grupo (identificadas por la red y su router). En una red desconocida, como el Wi-Fi de una cafetería o de un hotel, un ordenador permanece en silencio: no se anuncia ni acepta conexiones entrantes, pero encuentra tu dispositivo que esté en esa red y se conecta a él, por ejemplo un teléfono con la app abierta.

**Redes locales separadas**: el descubrimiento de red local (mDNS) no atraviesa routers entre redes locales separadas, como una red dedicada para dispositivos inteligentes. Puedes unir dos redes locales de tres maneras:

- Ejecutar Connect Beyond Borders en un router conectado a ambas redes.
- Dar a un ordenador o dispositivo pequeño la dirección de un ordenador de la otra red ([dispositivos pequeños](../../member/README.md#install)).
- Activar **Internet** en los dispositivos de ambas redes ([por internet](#over-the-internet-the-server)).

## Por internet: el servidor

Cuando un portátil o un teléfono sale de tu red local, no puede encontrar tus otros dispositivos mediante descubrimiento local. Para seguir sincronizando, tus dispositivos se encuentran en un **servidor**: `cbb.tools`, que mantiene el proyecto, o [uno propio](over-the-internet.md#a-server-of-your-own). Un grupo usa un solo servidor, y todos sus dispositivos usan el mismo.

![Por internet, un portátil y un teléfono se conectan al servidor por TLS 1.3, y también lo hacen un sobremesa y una Raspberry Pi en la red local. El servidor no lee nada](../images/server.svg)

El servidor hace dos cosas:

1. **Transmite los datos.** Cada dispositivo con **Internet** activado mantiene una conexión HTTPS con el servidor. Lo que otro dispositivo le envía llega al momento.
2. **Guarda un buzón para cada dispositivo.** Cuando un dispositivo está en reposo, una copia espera en su buzón hasta que el dispositivo despierta o se acaba el tiempo de la copia, 5 minutos salvo que lo cambies. Una acción rápida o un pegado remoto espera 10 segundos, y nada permanece más de una hora.

- **El servidor no puede leer nada.** Tus dispositivos sellan todo entre sí antes de enviarlo, y el servidor no tiene ninguna de sus claves. No es un dispositivo de tu grupo.
- **Las imágenes y los archivos** solo pasan por un servidor propio. `cbb.tools` lleva textos, pegados remotos y acciones rápidas.
- **En la red local** tus dispositivos se conectan directamente. Solo lo que se pierde un dispositivo en reposo va a su buzón.
- **Cuando el servidor no responde,** tus dispositivos lo avisan y siguen sincronizando en la red local.

Para los pasos de configuración, consulta [Por internet](over-the-internet.md).

## Qué puede ver el servidor

| | |
|---|---|
| Tus copias, archivos y comandos | No |
| Qué dispositivo envió algo | No |
| Nombres de dispositivos, el nombre o las claves de tu grupo | No |
| La dirección de red de cada dispositivo y cuándo está conectado | Sí |
| Cuándo llega algo para un dispositivo y aproximadamente cuánto ocupa | Sí |

Connect Beyond Borders no usa cuentas, ni almacenamiento en la nube, ni telemetría. Cuando la sincronización por internet está desactivada, el servicio en un ordenador se comunica únicamente en la red local. Cuando la sincronización por internet está activada, el servicio se comunica únicamente con tu red local y con el servidor de tu grupo. El programa aplica este límite en todos los sistemas, y Linux y Windows lo refuerzan además con reglas de red del sistema.

Cuando la app del teléfono está cerrada y las notificaciones están activadas, un dispositivo que necesita el teléfono puede despertarlo, por ejemplo para un archivo que se le envía. Lo pide a `cbb.tools` y al servicio de notificaciones push del teléfono. El aviso no contiene nada de tus copias ni de tu grupo: el teléfono recoge lo que le espera de tus propios dispositivos. Una copia para todo el grupo no despierta ningún teléfono.

Para ver una lista completa de qué pueden ver otras partes (como tu red Wi-Fi, las comprobaciones de actualizaciones y las tiendas de apps), lee [Privacidad: quién ve qué](privacy.md). Para la especificación técnica completa, consulta [Diseño](../design.md) y [Protocolo](../protocol.md).
