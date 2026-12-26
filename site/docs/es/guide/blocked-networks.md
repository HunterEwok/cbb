<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: 4cf595379c2c -->
# Redes que bloquean las conexiones

Para cualquiera cuyos dispositivos sincronicen por internet con datos móviles, pero no en el Wi-Fi de un hotel, una oficina o un centro educativo.

> Los ajustes de la versión 0.6.3 para este tipo de redes están en [su propia guía](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/blocked-networks.md).

## Qué ve la red

Un dispositivo llega a tu [hub](over-the-internet.md) mediante una sola conexión: HTTPS con TLS 1.3, en el puerto TCP del hub, el 8765 o el que elegiste. La red ve la dirección del hub, el puerto, cuándo hablan los dispositivos y cuánto. No ve ninguna de tus copias. Nada disfraza la conexión, así que una red que quiera bloquearla puede hacerlo.

## Qué ayuda

| La red | Qué ayuda |
|---|---|
| te pide iniciar sesión primero en una página web | Abre un navegador e inicia sesión |
| bloquea el puerto del hub | Otro puerto ([Por internet](over-the-internet.md#2-turn-it-on-on-the-hub)), por encima de 1023. Lleva después cada dispositivo una vez a la red local para que conozca la nueva dirección |
| deja pasar solo sitios web o una lista de direcciones | Datos móviles, otra red o una VPN que ejecute tu sistema y que la red permita |

Dos dispositivos en la misma red no necesitan el hub: se conectan directamente donde la red permite que los dispositivos se comuniquen entre sí.
