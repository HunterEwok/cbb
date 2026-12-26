<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Running your own servers

For administrators who want to know which servers a group needs and who runs them.

- **On the local network** a group needs no server: the devices connect to each other.
- **Over the internet** the devices meet at the server with mailboxes. A computer of the group runs it, the **hub**:
  [Over the internet](../guide/over-the-internet.md) says how to make one. It comes with `cbb`, so there is nothing more to
  install. How it is kept apart from the device's keys is in [The server on a hub](../mailbox-hub.md), and what it sees in
  [Privacy](../guide/privacy.md#what-the-devices-in-between-see).
- **Its limits** are fixed on a hub. The program `cbb-mailbox`, which serves strangers too, has them in a file
  ([Settings of the server](../mailbox-settings.md)). No group can use a server outside the group yet.

## The forwarder and the blind relay

The programs `cbb forward` and `cbb relay` belong to release 0.6.3, and only devices with that release use them. How to
install, configure, back up and stop them is in [that release's
guide](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/admin/self-hosting.md).

The project's servers at `cbb.tools` run both until the devices have moved on. The [terms of the public
servers](https://cbb.tools/en/terms.html) hold for them, and [the servers' budget](../relay-budget.md) says how they are
watched.
