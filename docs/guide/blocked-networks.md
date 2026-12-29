<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Networks that block connections

For anyone whose devices sync over the internet on mobile data, but not on the Wi-Fi of a hotel, an office
or a school.

> The settings of release 0.6.3 for such networks are in
> [its own guide](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/guide/blocked-networks.md).

## What a network sees

A device reaches the [server of your group](over-the-internet.md) over HTTPS with TLS 1.3: `cbb.tools` on TCP port 443,
the port of every website, or a server of your own on its port, 8765 unless you chose another. The network sees the
address of the server, the port, when a device talks and how much. It sees none of your copies. A close look can tell the
connection from that of a browser, so a network that wants to block it can.

## What helps

| The network | What helps |
|---|---|
| asks you to sign in on a web page first | Open a browser and sign in |
| blocks the port of your own server | Port 443. Put the server [behind a web server](../admin/server.md#behind-a-web-server) with a site and a certificate, and give the group the new link |
| blocks the address of the server | A server of your own at another address, mobile data, or a VPN that your system runs and that the network allows |
| lets only a list of addresses through | Mobile data, another network, or such a VPN |

A server of your own looks like a website only behind a real one on port 443, with a certificate of a public CA. With the
certificate that it makes itself, whoever connects to it can tell that it is no website. The secret path in its link then
keeps strangers out and hides nothing.

Two devices on the same network do not need the server: they connect directly where the network lets devices reach
each other.
