<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 18e50ef9dc2e -->
# Las apps

Para cualquiera que use las apps de Connect Beyond Borders en un teléfono, una tableta, un reloj, un televisor o un ordenador. Para instalar el servicio en segundo plano en ordenadores, routers y servidores, consulta [Instalación](install.md). Para los detalles técnicos, consulta [Especificación de las apps](../apps.md).

Connect Beyond Borders ofrece apps nativas para teléfonos, tabletas, relojes, Android TV y ordenadores de escritorio. Las apps de teléfono pueden guardar la clave principal del grupo y gestionar dispositivos; las apps de escritorio ofrecen una ventana y un icono de menú sobre el servicio en segundo plano que se ejecuta en ese ordenador.

## Apps disponibles

| App | Dónde conseguirla | Notas |
|---|---|---|
| **Android** (Android 10 o posterior) | `cbb-X.Y.Z.apk` en cada [versión en GitHub](https://github.com/HunterEwok/cbb/releases) | Incluye compatibilidad con relojes Wear OS, actualizaciones automáticas y notificaciones push |
| **Android sin Google** (compilación F-Droid) | `cbb-fdroid-X.Y.Z.apk` en cada [versión en GitHub](https://github.com/HunterEwok/cbb/releases) | Compilación reproducible sin servicios de Google Play; usa UnifiedPush para avisos con la app cerrada y omite Wear OS |
| **Android TV, Google TV y Fire OS** | El mismo APK de Android (`cbb-X.Y.Z.apk` o `cbb-fdroid-X.Y.Z.apk`) | Interfaz para mando direccional; se une como miembro de solo recepción |
| **iPhone y iPad** (iOS 17 o posterior) | Llega en la versión 0.7; mientras tanto, compilada desde `apps/ios` con Xcode | El control del Centro de control requiere iOS 18 o posterior |
| **Apple Watch** (watchOS 10 o posterior) | Incluida con la app del iPhone | Funciona a través del iPhone emparejado y, cuando este no está al alcance, por internet |
| **Wear OS** (Wear OS 3 o posterior) | `cbb-wear-X.Y.Z.apk` en cada [versión en GitHub](https://github.com/HunterEwok/cbb/releases) (instalar con `adb install`) | Funciona a través del teléfono Android emparejado (compilación completa) |
| **Aurora OS y Sailfish OS** | Compilada desde `apps/silica` (RPM firmados para Aurora OS 5.1.5) | Guarda las claves en OP-TEE (la clave principal, tras un PIN de la app) en Aurora 5; claves en archivo en Aurora 4 y Sailfish OS |
| **HarmonyOS** (HarmonyOS 5 o posterior, teléfono, tableta y reloj) | Espera a AppGallery; mientras tanto, compilada desde `apps/harmony` | Guarda las claves en HUKS; la app del reloj funciona a través del teléfono HarmonyOS emparejado |
| **App para Mac** (macOS 14 o posterior) | `cbb-X.Y.Z.pkg` en cada [versión en GitHub](https://github.com/HunterEwok/cbb/releases) | App de la barra de menús instalada junto con el servicio en segundo plano |
| **App de bandeja para Linux y Windows** | Incluida en los archivos de versión de Windows y Linux (x86-64, ARM64) | Se instala automáticamente con el servicio (requiere GTK 4 y WebKitGTK 6.0 en Linux) |

Para ver qué apps se han probado en hardware real frente a emuladores y CI, consulta [Paridad entre plataformas](../parity.md#on-real-devices).

## Teléfonos

### Crear un grupo o unirse a uno

Cuando abres la app sin ningún grupo configurado, tienes tres opciones:

- **Crear un grupo:** La app crea la clave principal del grupo dentro del hardware de seguridad de tu teléfono (Secure Enclave en iPhone, Keystore en Android, OP-TEE en Aurora OS 5 o HUKS en HarmonyOS) y te pide confirmar con tu cara, huella, código o (en Aurora OS) el PIN propio de la app. Después muestra una sola vez la **clave de recuperación** del grupo y ofrece **Escribir en una hoja**, **Escribir en la YubiKey** (por NFC o USB-C donde sea compatible), o ambas. Cuando la guardes, la app abre **Inicio**, donde **+** añade un dispositivo.
- **Unirse a un grupo:** Abre la cámara para escanear el código que **Añadir un dispositivo** muestra en el dispositivo principal del grupo. **Mostrar código QR** muestra en su lugar el código QR y los ocho dígitos de este teléfono, para que el dispositivo principal los escanee o los escriba. Un teléfono siempre se une como miembro; el dispositivo principal puede hacerlo administrador después.
- **Unirse con una invitación:** Se une a un grupo por internet, a través del servidor del grupo. Escanea el código QR de la invitación o toma su texto; también abre el archivo de la invitación.

Para añadir un dispositivo desde **Inicio** en el dispositivo principal, toca **+** y elige **Añadir un dispositivo** o **Enviar una invitación** (para un dispositivo que [no está en la red local](over-the-internet.md#a-computer-that-is-not-on-the-local-network-an-invitation)). **Añadir un dispositivo** abre la cámara para escanear el código del dispositivo nuevo. También puedes escribir los ocho dígitos que muestra el dispositivo nuevo, o dejar que un dispositivo nuevo con cámara escanee el código de este teléfono (**Mostrar código QR**). Después, la app pregunta por el dispositivo nuevo por su nombre.

### Sincronización diaria

La pantalla **Inicio** muestra cuántos dispositivos están en línea junto con dos interruptores:

- **Sincronizar** (icono de la casa): Toca para desactivar o activar la sincronización en este teléfono. Mantén pulsado para pausar la sincronización durante 15 minutos, 1 hora, 8 horas o hasta que vuelvas a activarla. Mientras la sincronización está desactivada, tu portapapeles es privado de este teléfono.
- **Internet** (icono de globo): Activa o desactiva la sincronización por internet. Mientras **Sincronizar** está desactivado, **Internet** espera hasta que vuelvas a activar **Sincronizar**.

En iPhone y iPad son dos botones redondos junto al número: un globo para **Internet** y un símbolo de encendido que desactiva o activa CBB en este teléfono. Un botón desactivado aparece tachado. Mientras CBB está desactivado, **Internet** conserva su posición y no se puede pulsar. El símbolo de la parte inferior de **Inicio** muestra cómo va la sincronización:

- **Barras de señal verdes:** Todo va bien.
- **Casa amarilla:** Solo está activada la red local.
- **Wi-Fi en una señal de prohibición:** CBB está desactivado en este teléfono.
- **Wi-Fi con un signo de exclamación:** Algo va mal. Tócalo para ver por qué y qué hacer.

Los avisos del grupo se muestran de uno en uno; uno que cierres no vuelve a aparecer.

Debajo de la cabecera, **Inicio** muestra los avisos del grupo, la última copia recibida (con un botón **Copiar** para devolverla a tu portapapeles) y los dispositivos de tu grupo en mosaicos o en lista. Cada mosaico de dispositivo muestra su estado de conexión con un punto, en iPhone, iPad y Mac con un icono vivo o atenuado; la página de detalles lo muestra con texto.

La forma de copiar y pegar depende del sistema operativo de tu teléfono:

- **Abrir la app (todos los teléfonos):** Cuando abres **CBB** o vuelves a ella desde segundo plano, envía tu portapapeles si copiaste algo nuevo; si no, trae la última copia del grupo. Mientras la app permanece abierta en pantalla, las copias entrantes entran automáticamente en tu portapapeles.
- **iPhone:** iOS solo deja a las apps leer el portapapeles en primer plano. En la primera configuración, permite **Pegar desde otras apps** en los Ajustes de iOS para que iOS no pregunte cada vez (si lo rechazas, aparece un botón de pegado del sistema en **Inicio**). Fuera de la app, intercambia tu portapapeles con el grupo en un solo gesto con el atajo **CBB** de la app o con el widget de la pantalla de inicio **Sincronizar portapapeles**. Para usar el atajo con un doble toque en la parte trasera del teléfono:
  1. En **CBB**, abre **Ajustes** y toca **Añadir el atajo de Tocar atrás**.
  2. Elige **Atajos** y después **Añadir atajo**.
  3. En los **Ajustes** de iOS, abre **Accesibilidad** → **Tocar** → **Tocar atrás** → **Doble toque** y elige **CBB**.

  A partir de entonces, dos toques en la parte trasera del teléfono envían lo que copiaste, o traen lo que copió un ordenador, sin abrir la app. También puedes asignar el atajo **CBB** al botón de Acción o ejecutarlo diciendo su nombre a Siri. Usa el control **Sincronizar** en el Centro de control (iOS 18 o posterior) para activar o desactivar la sincronización. **Compartir → Connect Beyond Borders** pone en cola texto, enlaces, imágenes o archivos (hasta 50 MB juntos) y los envía la próxima vez que abras **CBB**. En iOS 17 o posterior, la Dynamic Island y la pantalla de bloqueo muestran un emparejamiento activo, el tiempo de conexión al servidor y la confirmación de sincronización (nunca el texto del portapapeles).
- **Android:** Las copias de tus ordenadores llegan automáticamente al portapapeles de tu teléfono en segundo plano. Para enviar también automáticamente las copias de tu teléfono, activa **Sincronización del portapapeles** en **Ajustes** (un servicio de accesibilidad; en Android 13 o posterior, las instalaciones por APK requieren primero **Permitir ajustes restringidos** en Información de la app). Sin **Sincronización del portapapeles**, envía con un toque usando:
  - **Enviar** en la notificación permanente de CBB
  - El widget de la pantalla de inicio **Enviar portapapeles**
  - **Compartir → Connect Beyond Borders** o el menú de selección de texto (hasta 100 MB para archivos)
  - **Enviar** en el menú que aparece al mantener pulsado el icono de CBB, que también puedes arrastrar a la pantalla de inicio como un botón propio; en un Pixel también lo ejecuta Toque rápido (**Ajustes** → **Sistema** → **Gestos** → **Toque rápido** → **Abrir aplicación** y luego el engranaje junto a CBB)
  - El mosaico **Sincronizar** en los Ajustes rápidos de Android activa o desactiva la sincronización (mantén pulsado para abrir la app).
- **Aurora OS y HarmonyOS:** Abrir la app sincroniza como arriba. **Compartir → Connect Beyond Borders** envía texto y pregunta a qué dispositivo van las imágenes y los archivos; en HarmonyOS el texto sale la próxima vez que abras **CBB**. Aurora OS muestra el estado en la portada de la app, donde también se desactiva y activa la sincronización; HarmonyOS incluye un widget de pantalla de inicio y estado en Live View.

Para imágenes, texto con formato y dónde se guardan los archivos recibidos, consulta [Imágenes, archivos y texto con formato](images-and-files.md).

### Organizar dispositivos

Puedes ordenar tus dispositivos en un orden personalizado y agruparlos en **colecciones** (por ejemplo, «Oficina» o «Casa»). Tu disposición y tus colecciones se quedan solo en ese dispositivo y nunca se comparten con el grupo ni con ningún servidor.

- Cambia entre **Mosaicos** y **Lista** (y **Órbita** en tabletas y escritorios) desde el menú de **Inicio**.
- Inicia **Ordenar dispositivos** desde el menú (o mantén pulsado un mosaico) para arrastrar dispositivos a su orden o soltarlos en colecciones, o usa **Volver al orden del grupo** para restablecerlo.
- Cuando un grupo tiene más de 12 dispositivos, **Inicio** muestra una barra de búsqueda y los filtros **En línea** y **Requiere atención**.

### Gestionar dispositivos

Toca cualquier dispositivo en **Inicio** para ver su estado, función, sistema operativo y versión de Connect Beyond Borders, con detalles técnicos adicionales (tipo de dispositivo, dirección MAC, ID del dispositivo) en **Más**.

La página de un dispositivo tiene los botones que tu teléfono puede usar en él:

- **Sincronizar** o **Silenciar / Quitar silencio:** Activar o desactivar la sincronización en un ordenador conectado, o silenciar cualquier dispositivo durante 15 minutos, 1 hora, 8 horas o hasta que se le quite el silencio (también puedes silenciar directamente desde el botón de la esquina de un mosaico de dispositivo).
- **Pegar:** Enviar texto, imágenes o archivos directamente a la app activa de un ordenador que tenga activado el pegado remoto ([Pegado remoto](remote-paste.md)).
- **Acciones rápidas:** Ejecutar acciones permitidas como bloquear o suspender un ordenador ([Acciones rápidas](quick-actions.md)).
- **Hacerlo administrador** (solo dispositivo principal): Permitir que otro teléfono u ordenador [empiece a añadir dispositivos](#add-a-device-on-an-admin). Tú confirmas cada uno en el dispositivo principal. Los Mac con chip de Apple o chip T2 guardan sus claves en el Secure Enclave, y los PC con Linux y Windows con TPM las guardan en el TPM. Quien copie las claves de un dispositivo que las guarda en un archivo puede actuar como este administrador, y la app avisa de ello primero ([Claves y atestación](keys.md#admins-and-attestation)).
- **Renombrar** y **Quitar** (solo dispositivo principal): Dar otro nombre a un dispositivo o quitarlo del grupo.

Cada acción que cambia el grupo pide tu cara, huella, código o (en Aurora OS 5) tu PIN de administrador. El elemento seguro del teléfono verifica el PIN, y siete PIN incorrectos bloquean de forma permanente el almacén de claves que protege. El teléfono ya no puede cambiar el grupo. Como el bloqueo se mantiene aunque el teléfono abandone el grupo, este solo puede volver a ser dispositivo principal después de reinstalar **CBB**.

### Añadir un dispositivo en un administrador

Cuando no tienes a mano el dispositivo principal, un administrador empieza a añadir el dispositivo y tú lo confirmas en el dispositivo principal:

1. En el dispositivo nuevo, elige **Unirse a un grupo**. Muestra un código QR y ocho dígitos.
2. En el administrador, elige **Añadir un dispositivo**, escanea el código o escribe los dígitos y confirma con tu cara, huella o código. Para ello, el teléfono necesita un bloqueo de pantalla.
3. En el dispositivo principal, abre **CBB**. **Inicio** dice **NOMBRE pide unirse al grupo. Reenviado por ADMINISTRADOR.** Toca **Responder**, comprueba que es el dispositivo que estás añadiendo y toca **Añadir**.

**Resultado:** El dispositivo nuevo, el administrador y el dispositivo principal indican que se ha unido.

- El código vale 5 minutos. Si el dispositivo principal estuvo apagado más tiempo, empieza de nuevo.
- El dispositivo principal y el nuevo tienen que estar en la misma red local. El administrador solo transmite el código.
- Si aparece una pregunta que no iniciaste tú, toca **No añadir** y comprueba si el administrador sigue en tu poder.
- **Sin la pregunta:** activa **Ajustes > Ajustes avanzados > Añadir sin preguntar** en el dispositivo principal. Entonces pregunta una vez por cada administrador, cuyo dispositivo puede abrir desde ese momento la clave del grupo.
- Lo hacen las apps para iPhone, iPad y Mac. En otros ordenadores lo hace `cbb pair` ([Sin la app](without-app.md#3-add-a-second-admin-and-keep-your-recovery-sheet-safe)).

### Un segundo teléfono y un teléfono perdido

- **Añadir un segundo teléfono:** En el segundo teléfono, toca **Unirse a un grupo** y luego **Mostrar código QR**. En tu teléfono principal, toca **+**, elige **Añadir un dispositivo** y escanea ese código. El segundo teléfono se une como miembro.
- **Si se pierde un teléfono:** Quítalo desde **Inicio** en el dispositivo principal. Tus demás dispositivos siguen en el grupo. Si el teléfono perdido era el **dispositivo principal**, abre **Ajustes > Mover el grupo a este dispositivo** en otro dispositivo del grupo, aporta tu clave de recuperación (hoja o YubiKey) y deja sin marcar el teléfono perdido para que el grupo lo rechace. Consulta [Si se pierde un dispositivo](lost-device.md).

### Ajustes

Los ajustes básicos aparecen primero en la pantalla **Ajustes**:

- **Apariencia y tema:** Elige apariencia **Sistema**, **Oscuro** o **Claro** y uno de **doce temas** (Pizarra, Plano, Preciso, Cristal, Suave, Suizo, Hardware, Art déco, Cristal líquido, Terminal, Retro y Papel). Android 12 y posteriores también ofrecen **Material You** (colores del fondo de pantalla); Aurora OS sigue el ambiente del sistema.
- **Idioma:** Seguir el idioma del sistema o elegir entre ocho idiomas: inglés, chino (simplificado), español, ruso, árabe, suajili, hebreo e hindi. El árabe y el hebreo muestran la interfaz de derecha a izquierda.
- **Notificaciones:** Activa o desactiva interruptores individuales para dispositivos que se unen o salen, cambios de administrador, cambios del dispositivo principal y problemas con la conexión al servidor (en iPhone, en **Ajustes avanzados**, **Avisarme cuando**). En Android, **Avisarme cuando la app esté cerrada** permite que tus dispositivos despierten el teléfono cuando lo necesitan, con un aviso push que no contiene nada de tus copias; el interruptor indica qué llegan a saber Google y el servicio push del proyecto. HarmonyOS tiene el mismo interruptor, con Huawei en lugar de Google, y Huawei entrega estas notificaciones solo en China continental. En iPhone, **Activar notificaciones** aparece mientras las notificaciones están desactivadas e indica qué llegan a saber Apple y el servicio push del proyecto; cuando las permites, tus dispositivos pueden despertar el teléfono del mismo modo, y se desactivan en los ajustes de iOS.
- **Clave de recuperación** (en el dispositivo principal), o en otros teléfonos **Mover el grupo a este dispositivo** en **Ajustes avanzados**.
- **Abandonar el grupo:** Borra las claves de este teléfono y los datos del grupo manteniendo tus preferencias. Los dispositivos del grupo que están encendidos quitan este teléfono de sus listas al instante. Si este teléfono es el dispositivo principal y quedan otros dispositivos, el botón es **Cerrar el grupo**: los nombra, y el grupo termina para todos ellos. Los dispositivos encendidos lo borran al instante; los apagados, cuando vuelvan a conectar con este teléfono. Por eso este teléfono sigue en el grupo cerrado; abandónalo en él cuando todos los demás hayan estado encendidos.
- **Acerca de y detalles de errores:** Toca la fila **Versión** siete veces para mostrar **Mostrar detalles de los errores**, que muestra la causa subyacente debajo de los mensajes de error cortos cuando informas de un problema. En Android (APK completo de la versión), **Acerca de** también incluye comprobación de actualizaciones y ajustes de actualización automática.

Activa **Ajustes avanzados** para acceder a:

- **Por qué no se sincroniza:** Explica en palabras sencillas por qué este dispositivo no se sincroniza y qué hacer a continuación (en iPhone y iPad está en **Inicio**, mientras algo va mal).
- **Grupo** (solo en el dispositivo principal): Configura **Duración de una copia** (de 1 minuto a 1 hora; 5 minutos por defecto), **Duración de un secreto** (de 5 segundos a 2 minutos; 60 segundos por defecto) y **Exigir atestación** ([Claves y atestación](keys.md#require-attestation)).
- **Laboratorio** (Android, Aurora OS y HarmonyOS): Funciones experimentales como el teclado Bluetooth ([El laboratorio](lab.md)).

### Tabletas y plegables

En pantallas anchas —iPads, tabletas Android, tabletas Aurora, tabletas HarmonyOS y plegables desplegados—, la app cambia automáticamente a una vista dividida con una barra lateral (secciones para **Todos los dispositivos**, colecciones y ajustes), una opción de vista **Órbita**, un panel de detalles de dispositivo en paralelo, atajos de teclado y arrastrar y soltar (suelta texto o archivos sobre un mosaico de dispositivo para pegado remoto, o junto a los mosaicos para copiar al grupo). En una ventana estrecha, como el modo de pantalla dividida, vuelve a la disposición de teléfono.

### Android TV

Instalar el APK de Android en Android TV, Google TV o Fire OS ofrece una interfaz navegable con el mando direccional. Un televisor que se une a un grupo muestra un código QR y ocho dígitos, que el dispositivo principal del grupo escanea o escribe, y funciona como miembro de solo recepción.

## Relojes

Las apps para **Apple Watch**, **Wear OS** y **reloj HarmonyOS** funcionan a través de su teléfono emparejado y nunca muestran tu portapapeles. Cada app de reloj muestra:

- Cuántos dispositivos están en línea y la lista de dispositivos (organizada según las colecciones de tu teléfono)
- Los eventos recientes del grupo (relojes Wear OS y HarmonyOS)
- Los interruptores **Sincronizar** (casa) y **Internet** (globo) de tu teléfono

Apple Watch usa los colores de tu iPhone y tiene dos páginas. La primera muestra el mismo símbolo de conexión que el iPhone, cuántos dispositivos están en línea y dos botones: un símbolo de encendido para CBB en tu iPhone y un globo para **Internet**. Si algo va mal, dice qué es; toca el símbolo para ver más. Gira la corona Digital Crown para ver los dispositivos.

En Apple Watch cada dispositivo abre su tarjeta, donde las acciones de administrador del iPhone (convertirlo en administrador o deshacerlo) piden a tu iPhone que las haga; abre CBB en el iPhone si lo indica.

Para añadir un Apple Watch, abre CBB en el reloj y toca **Unirse a un grupo**: muestra un código que escaneas en su propio iPhone con **Añadir un dispositivo**. Ese iPhone tiene que ser el dispositivo principal del grupo. Si lo es otro, como un Mac, crea allí una invitación y ábrela en el iPhone mientras el reloj muestra su código. El reloj es un dispositivo más y sigue en el grupo cuando el iPhone lo abandona.

Cuando su iPhone no está al alcance, el Apple Watch se conecta a tu grupo por internet por sí mismo. Para desactivarlo, usa **Sincronizar sin iPhone** en los ajustes del reloj. Con [un servidor propio](../admin/server.md#behind-a-web-server) solo funciona si este tiene un certificado de una autoridad pública, como Let's Encrypt.

## Apps de escritorio

La **app para Mac** (barra de menús) y la **app de bandeja para Linux y Windows** (bandeja del sistema) se conectan al servicio en segundo plano que ya se ejecuta en tu ordenador. Tu portapapeles se sincroniza automáticamente tanto si la ventana de la app está abierta como cerrada, así que no hay botones manuales de Enviar ni de Obtener.

Ambas apps de escritorio ofrecen:

- **Icono en la bandeja del sistema o en la barra de menús:** Muestra el número de dispositivos en línea, **Sincronizar** (con duraciones de pausa), **Internet**, **Abrir CBB**, **Ajustes**, avisos de actualización y **Salir**.
- **Ventana principal:** Muestra los dispositivos como **Mosaicos**, **Lista** u **Órbita**, admite orden personalizado y **colecciones**, muestra avisos y alertas del grupo y abre el panel de detalles de un dispositivo junto a la lista.
- **Inicio y emparejamiento:** Cuando no estás en un grupo, ofrece **Crear un grupo**, **Unirse a un grupo**, **Unirse con una invitación** (pega su texto) y **Mover el grupo a este ordenador** (usando una clave de recuperación). En el dispositivo principal del grupo, **+** añade un dispositivo por los ocho dígitos que muestra, muestra un código QR para que lo escanee un teléfono, o envía una invitación.
- **Controles de administrador:** Te permite silenciar dispositivos. En el dispositivo principal también quita y renombra dispositivos, hace administradores y ajusta las duraciones y la atestación del grupo. Las acciones que cambian el grupo piden tu contraseña de administrador o la confirmación del sistema (Touch ID, Windows Hello o polkit).
- **Pegado remoto en macOS:** La app para Mac actúa como receptor de pegado remoto mientras está abierta, una vez que le concedes permiso de Accesibilidad en **Ajustes del Sistema > Privacidad y seguridad > Accesibilidad**.
- **Ajustes:** Apariencia, los doce temas, ocho idiomas, **Abrir al iniciar sesión**, **Ajustes avanzados** (en la app de la bandeja, incluido **Por qué no se sincroniza**) y **Mostrar detalles de los errores** (siete clics en la versión). La app para Mac tiene los mismos dos botones redondos y el mismo símbolo de conexión en la parte inferior de su ventana que el iPhone (apunta al símbolo para leer por qué y haz clic para ver más).

## En un terminal

En un ordenador sin escritorio, o por SSH, ejecuta:

```sh
cbb ui
```

Abre las mismas pantallas que las apps de escritorio, escritas en texto: tus dispositivos, añadir y unirse, archivos y ajustes. Funciona en todos los ordenadores salvo Windows.

- **Teclas:** Tab y las flechas mueven, Intro pulsa, Espacio abre el menú de un dispositivo, Esc vuelve atrás y Ctrl+C cierra la app. Tu portapapeles sigue sincronizándose.
- **Añadir un teléfono:** la app muestra en el terminal un código QR para que lo escanee el teléfono. Otro ordenador se une con sus ocho dígitos.
- **Cambiar el grupo:** ejecuta `sudo cbb ui` si la app dice que solo el administrador puede hacerlo.

Cuando algo no funciona como se esperaba, consulta [Solución de problemas](troubleshooting.md).
