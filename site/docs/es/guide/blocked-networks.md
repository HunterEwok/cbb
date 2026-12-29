<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 70c81a9230d2 -->
# Redes que bloquean las conexiones

Para cualquiera cuyos dispositivos sincronicen por internet con datos móviles, pero no en el Wi-Fi de un hotel, una oficina o un centro educativo.

> Los ajustes de la versión 0.6.3 para este tipo de redes están en [su propia guía](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/blocked-networks.md).

## Qué ve la red

Un dispositivo llega al [servidor de tu grupo](over-the-internet.md) mediante HTTPS con TLS 1.3: `cbb.tools` en el puerto TCP 443, el puerto de cualquier sitio web, o un servidor propio en su puerto, el 8765 salvo que eligieras otro. La red ve la dirección del servidor, el puerto, cuándo habla un dispositivo y cuánto. No ve ninguna de tus copias. Un examen atento puede distinguir la conexión de la de un navegador, así que una red que quiera bloquearla puede hacerlo.

## Qué ayuda

| La red | Qué ayuda |
|---|---|
| te pide iniciar sesión primero en una página web | Abre un navegador e inicia sesión |
| bloquea el puerto de tu propio servidor | El puerto 443. Pon el servidor [detrás de un servidor web](../admin/server.md#behind-a-web-server) con un sitio y un certificado, y da al grupo el enlace nuevo |
| bloquea la dirección del servidor | Un servidor propio en otra dirección, datos móviles o una VPN que ejecute tu sistema y que la red permita |
| deja pasar solo una lista de direcciones | Datos móviles, otra red o una VPN de ese tipo |

Un servidor propio solo parece un sitio web detrás de uno real en el puerto 443, con un certificado de una CA pública. Con el certificado que genera por sí mismo, quien se conecte a él puede distinguir que no es un sitio web. En ese caso, la ruta secreta de su enlace mantiene fuera a los desconocidos, pero no oculta nada.

Dos dispositivos en la misma red no necesitan el servidor: se conectan directamente donde la red permite que los dispositivos se comuniquen entre sí.
