<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- source: e79996fc56c4 -->
# Por internet

Para cualquiera que quiera que sus dispositivos sigan sincronizando fuera de su red local. En esta página conviertes uno de tus ordenadores en un **hub** y activas la sincronización por internet en tus demás dispositivos.

> Con la versión 0.6.3 un grupo llega a su hub de otra manera, y esa versión no puede conectarse con la versión de esta página. Sus pasos están en [su propia guía](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/over-the-internet.md).

En la red local, tus dispositivos se conectan directamente. Por internet, se encuentran en el hub: reenvía lo que tus dispositivos se envían entre sí y lo guarda para un dispositivo en reposo. El servidor del hub no puede leer nada de eso. Consulta [Cómo funciona](how-it-works.md#over-the-internet-the-hub) y [Privacidad: quién ve qué](privacy.md).

## 1. Elige el hub

Un **hub** es un ordenador, un router o una placa pequeña de tu grupo que ejecuta Linux, OpenWrt, macOS o FreeBSD. Un ordenador con Windows, un teléfono, un reloj y una [instalación de Linux sin root](install.md#without-sudo-rootless) nunca son un hub.

- **Permanece encendido.** Elige un servidor doméstico, un NAS, un router o una Raspberry Pi. Mientras el hub del grupo está apagado, tus dispositivos sincronizan solo en la red local.
- **Internet llega a él.** El hub necesita una dirección IPv4 pública propia, o un router con una que le reenvíe un puerto TCP.
- **Puede haber varios.** Cuando el hub no responde durante un minuto, un dispositivo pasa al siguiente que conoce.

## 2. Actívalo en el hub

Ejecuta estos comandos en el hub. En un router OpenWrt ya eres `root`, así que omite `sudo`.

1. Activa la sincronización por internet y acéptala:

   ```sh
   sudo cbb global on
   ```

   **Resultado:** Un ordenador con dirección pública propia ya es un hub, y puedes saltarte los dos pasos siguientes.

2. Detrás de un router, indica la dirección por la que internet llega a tu red y un puerto:

   ```sh
   sudo cbb global hub 203.0.113.7:8765
   ```

   También sirve un nombre de dominio que apunte a tu red. El comando pregunta si debe abrir el puerto en el cortafuegos de este ordenador.

3. En los ajustes de tu router, redirige ese **puerto TCP** al hub. Busca **Reenvío de puertos** (Port Forwarding) o **Servidor virtual** (Virtual Server).

Las apps tienen el mismo interruptor: activa **Internet** en la app para Mac o en la app de la bandeja. En la página de otro ordenador tuyo, **Convertirlo en hub** lo convierte en uno, una vez que su propio usuario haya activado **Internet** allí y una dirección apunte a él.

## 3. Actívalo en los demás dispositivos

Un dispositivo conoce el hub cuando encuentra a tu grupo en la red local, así que haz esto ahí.

- **Ordenadores y dispositivos pequeños:** Ejecuta `sudo cbb global on`, o `cbb global on` en una terminal de administrador en Windows. En la app para Mac o en la app de la bandeja, activa **Internet**.
- **Teléfonos:** Abre **CBB** y activa **Internet** (el globo) desde **Inicio**. Un teléfono sincroniza por internet mientras su app puede ejecutarse: en Android también en segundo plano, en los demás teléfonos mientras la app está abierta.

## 4. Compruébalo

1. Ejecuta esto en cada ordenador. Indica si la sincronización por internet está activada, qué hub usa el dispositivo y cualquier error:

   ```sh
   cbb global
   ```

2. Desactiva el Wi-Fi en un teléfono, para que use datos móviles, y copia una línea de texto.

   **Resultado:** El texto llega a tus otros dispositivos.

Si no es así, consulta [Solución de problemas: sincronización por internet](troubleshooting.md#sync-over-the-internet).

## Cuando internet no puede llegar a tu red

Muchos proveedores de internet colocan varios hogares detrás de una sola dirección pública (NAT de operador). Ahí no sirve ninguna redirección de puertos: pide al proveedor una dirección IPv4 pública. Hasta entonces tus dispositivos sincronizan solo en la red local.

## Sin ordenador para el hub

Un grupo solo de teléfonos sincroniza en una misma red local mientras las apps están abiertas. Para sincronizar por internet, añade un ordenador, un router o una placa pequeña que pueda ser hub.

## Qué pasa por el hub

Las copias, los pegados remotos, las acciones rápidas y los archivos pasan por el hub igual que en la red local. Un dispositivo en reposo recibe una copia cuando despierta, siempre que la copia siga vigente; los archivos necesitan que ambos dispositivos estén despiertos.

## Un ordenador que no está en la red local: una invitación

Un dispositivo nuevo se une en la red local del dispositivo principal o de un administrador. Todavía no se puede invitar desde otra red.

## Desactivarlo

- **Hacer que un ordenador deje de ser un hub:** Ejecuta `sudo cbb global hub off` en él, o `sudo cbb global hub off -on NAME` en otro ordenador tuyo. En las apps, abre su página y elige **Dejar de ser un hub**. Tus dispositivos pasan al siguiente hub. Cuando no hay ninguno, el comando se niega hasta que añades `-yes`, porque con eso termina la sincronización por internet.
- **Desactivarlo en un dispositivo:** Ejecuta `sudo cbb global off`, o desactiva **Internet** en su app. El dispositivo sincroniza solo en la red local, y un hub deja de serlo.
