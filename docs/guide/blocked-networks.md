<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Networks that block connections

For anyone whose devices sync over the internet on mobile data, but not on the Wi-Fi of a hotel, an office
or a school.

> The settings of release 0.6.3 for such networks are in
> [its own guide](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/blocked-networks.md).

## What a network sees

A device reaches your [hub](over-the-internet.md) over one connection: HTTPS with TLS 1.3, on the TCP port of the
hub, 8765 or the one you chose. The network sees the address of the hub, the port, when the devices talk and how
much. It sees none of your copies. Nothing disguises the connection, so a network that wants to block it can.

## What helps

| The network | What helps |
|---|---|
| asks you to sign in on a web page first | Open a browser and sign in |
| blocks the port of the hub | Another port ([Over the internet](over-the-internet.md#2-turn-it-on-on-the-hub)), above 1023. Bring each device to the local network once afterwards, so that it learns the new address |
| lets only websites or a list of addresses through | Mobile data, another network, or a VPN that your system runs and that the network allows |

Two devices on the same network do not need the hub: they connect directly where the network lets devices reach
each other.
