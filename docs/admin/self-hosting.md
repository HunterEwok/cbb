<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Running your own servers

For administrators who want to know which servers a group needs and who runs them.

- **On the local network** a group needs no server: the devices connect to each other.
- **Over the internet** the devices meet at the server with mailboxes: `cbb.tools`, which the project runs, or
  [one of your own](server.md). Both do the same. What a server sees is in [Privacy](../guide/privacy.md).
- **What it may hold** is in one file ([Settings of the server](../mailbox-settings.md)). `cbb.tools` carries texts and
  commands; images and files need one local network, or a server of your own.

## The forwarder and the blind relay

The programs `cbb forward` and `cbb relay` belong to release 0.6.3, and only devices with that release use them. How to
install, configure, back up and stop them is in [that release's
guide](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/admin/self-hosting.md).

The project's servers at `cbb.tools` run both until the devices have moved on. The [terms of the public
server](https://cbb.tools/en/terms.html) hold for them too, and [the servers' budget](../relay-budget.md) says how they are
watched.
