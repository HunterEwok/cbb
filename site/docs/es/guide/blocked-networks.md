<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: ac1c5693d5ef -->
# Redes que bloquean las VPN

Para cualquiera que sincronice por internet en redes que filtran o bloquean WireGuard, como el Wi-Fi de hoteles, redes de oficinas, operadores móviles o países con un filtrado estricto del tráfico. En esta página compruebas o cambias cómo disfraza el túnel tu hub.

**Esta página describe la versión 0.6.3.** La versión siguiente aún no sincroniza por internet; consulta [Sobre el bus](../bus.md#not-built).

Por internet, tus dispositivos llegan a tu hub por el túnel WireGuard de tu grupo. Por defecto, un hub usa WireGuard normal. Para las redes que filtran las VPN, activas tú mismo **AmneziaWG** y, con un reenviador compatible con VLESS, **VLESS**; volver a hacer hub un ordenador, desde ese ordenador o desde otro dispositivo, conserva lo que elegiste. Sea cual sea el disfraz, tus copias permanecen dentro de WireGuard, TLS 1.3 mutuo y cifrado de extremo a extremo; consulta [Cómo funciona](how-it-works.md#networks-that-block-vpns).

| Transporte | Qué ve la red | Requisitos | Dispositivos compatibles |
|---|---|---|---|
| **AmneziaWG** (`-obfuscate`) | Paquetes UDP con cabeceras y relleno aleatorios | Hub o reenviador | Ordenadores, dispositivos pequeños (salvo routers MIPS), teléfonos |
| **VLESS** (`-vless`, con AmneziaWG) | Una conexión HTTPS al sitio web del reenviador | Reenviador con VLESS activado (el reenviador del proyecto en `cbb.tools` lo tiene) | Ordenadores, dispositivos pequeños (salvo routers MIPS), teléfonos |
| **WireGuard normal** (predeterminado) | Paquetes UDP estándar de WireGuard | Hub o reenviador | Ordenadores, dispositivos pequeños (salvo routers MIPS), teléfonos |

## Cómo eligen los dispositivos

Cuando un hub usa un reenviador compatible con VLESS, los dispositivos que se conectan por internet prueban primero **AmneziaWG** por UDP, porque UDP es más rápido donde la red lo permite. Si UDP está bloqueado —como en redes que solo permiten tráfico web—, cambian automáticamente a **VLESS** por HTTPS (puerto TCP 443) hacia el reenviador y se quedan con el transporte que haya funcionado.

Cuando VLESS está activado, los dispositivos nunca retroceden a WireGuard normal, de modo que las redes con filtrado no ven tráfico VPN sin ocultar. Un hub sin reenviador ofrece solo AmneziaWG.

Ningún disfraz de túnel sirve en una red que solo permite conexiones a una lista fija de direcciones IP o dominios aprobados.

## Configurar el disfraz del túnel en la app de escritorio

En un hub que ejecute la app para Mac o la app de la bandeja para Linux y Windows:

1. Abre **CBB** y selecciona la página de dispositivo de este ordenador.
2. En **Redes estrictas**, activa o desactiva:
   - **Redes que bloquean las VPN (AmneziaWG)** para activar o desactivar AmneziaWG.
   - **Redes que solo dejan pasar la web (VLESS)** para activar o desactivar VLESS (requiere un reenviador compatible con VLESS).
3. Confirma con tu contraseña de administrador, Touch ID, Windows Hello o el aviso de polkit.
4. Conecta cada portátil y teléfono a la red local una vez para que reciba los ajustes actualizados del túnel del hub.

**Resultado:** El hub guarda los ajustes actualizados y los comparte con tus dispositivos la próxima vez que se encuentren en la red local.

## AmneziaWG

Para activar AmneziaWG en redes que bloquean las VPN:

1. Ejecuta en el hub (usa `-keep` para conservar las direcciones y el reenviador actuales del hub):

   ```sh
   sudo cbb global hub -keep -obfuscate
   ```

2. Conecta cada portátil y teléfono a la red local del hub una vez (mantén la app del teléfono abierta brevemente) para que reciba los ajustes nuevos.

**Resultado:** El hub genera parámetros aleatorios de AmneziaWG para tu grupo y los rota automáticamente con cada periodo de credenciales del servidor (más o menos cada tres semanas), compartiendo el siguiente conjunto con antelación. Para volver a WireGuard normal, que tiene menos sobrecarga en los paquetes, ejecuta `sudo cbb global hub -keep -no-obfuscate`; VLESS se desactiva con AmneziaWG.

## VLESS

VLESS transporta tu túnel disfrazado con AmneziaWG dentro de lo que para la red parece una conexión HTTPS normal al sitio web del reenviador. Mantener AmneziaWG dentro de VLESS oculta los tamaños de los paquetes de WireGuard, que de otro modo podrían destacar dentro de HTTPS.

1. **Elige un reenviador con VLESS:**
   - **El reenviador del proyecto en `cbb.tools`** ya tiene VLESS activado; para la red, tus dispositivos parecen visitar `cbb.tools`.
   - **Tu propio reenviador:** Ejecuta `cbb forward` detrás de un servidor web que tenga el certificado TLS de tu sitio:

     ```sh
     cbb forward -vless-xhttp vpn.example.org
     ```

     Configura tu servidor web para redirigir por proxy la ruta que imprime `cbb forward` hacia el oyente local del reenviador (`127.0.0.1:3276` por defecto), mientras sirve tus propias páginas web a todos los demás. Abre el **puerto TCP 443** en el cortafuegos del servidor junto a los puertos UDP y TCP 8764. Consulta [Tus propios servidores: VLESS en el reenviador](../admin/self-hosting.md#vless-on-the-forwarder).

2. **Apunta tu hub al reenviador:** En el hub, regístrate con el reenviador del proyecto o con el tuyo propio:

   ```sh
   sudo cbb global hub -forwarder default
   ```

   Para tu propio reenviador, pasa en su lugar su dirección y su clave:

   ```sh
   sudo cbb global hub -forwarder 198.51.100.9:8764 -forwarder-key KEY
   ```

   **Resultado:** El hub sirve WireGuard normal a través del reenviador.

3. **Activa VLESS:** En el hub, ejecuta:

   ```sh
   sudo cbb global hub -keep -vless
   ```

   **Resultado:** El hub activa AmneziaWG junto con VLESS y solicita VLESS al reenviador. Si el reenviador admite VLESS, envía al hub el nombre de su sitio y su ruta; de lo contrario, el hub se registra solo para UDP. Para desactivar VLESS manteniendo AmneziaWG, pasa `-no-vless` (por ejemplo, `sudo cbb global hub -keep -no-vless`).

4. **Sincroniza una vez en la red local:** Conecta cada portátil y teléfono a tu red local (y abre la app del teléfono brevemente) después de cambiar los ajustes del hub.

   **Resultado:** Tus dispositivos reciben la oferta VLESS del hub y la usan automáticamente siempre que UDP esté bloqueado.

## Consejos para países que filtran el tráfico

- **Configura y prueba en la red local antes de viajar.** Los dispositivos reciben los ajustes del túnel de un hub solo en tu red local.
- **Aloja tu reenviador fuera del país que filtra**, en un proveedor cuyas direcciones IP no estén bloqueadas allí.
- **Cuenta con el bloqueo de dominios:** El nombre de dominio del reenviador aparece en el saludo TLS (SNI). Si una red bloquea `cbb.tools`, ejecuta tu propio reenviador detrás de otro nombre de dominio.
- **Conserva tu VPN del sistema:** El túnel de Connect Beyond Borders se ejecuta dentro de la app como tráfico ordinario y no ocupa el espacio de VPN de tu teléfono, así que tu propia VPN sigue funcionando al mismo tiempo.
- **Renueva puntos de entrada bloqueados:** Si cambian los puntos de entrada del reenviador del proyecto y un dispositivo no puede alcanzarlos, exporta puntos de entrada firmados desde un ordenador conectado con `cbb global entries export` (o `-qr`) e impórtalos en el ordenador afectado con `sudo cbb global entries import STRING`.
- **Inspecciona los fallos:** Ejecuta `cbb global` en un portátil para ver por qué falló el túnel, y activa `CBB_DEBUG=1` en el servicio para ver los registros del saludo de WireGuard ([Solución de problemas: sincronizar por internet](troubleshooting.md#sync-over-the-internet)).
