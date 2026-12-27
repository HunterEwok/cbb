<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The settings of the server with mailboxes

For whoever runs `cbb-mailbox` or a hub. Every number that says what the
[server](mailbox.md) may hold is in one file, and a change needs no new build.

| Server | File |
|---|---|
| `cbb-mailbox` | `/etc/cbb-mailbox.conf`, or the one that `-settings FILE` names. Without a file it has the numbers of a hub, and only whoever has its [link](mailbox.md#the-link-of-a-server) may use it. |
| A [hub](mailbox-hub.md) | `cbb-mailbox.conf` in the [folder of its server](mailbox-hub.md#its-user-folder-and-socket). Without a file it has its own numbers. |

- `cbb-mailbox example` prints a file with every setting, its default and what it does. It is
  [`mailbox/cbb-mailbox.conf`](../mailbox/cbb-mailbox.conf) in the repository. `cbb-mailbox example open`
  prints the one of a server for everybody,
  [`mailbox/cbb-mailbox-open.conf`](../mailbox/cbb-mailbox-open.conf).
- **The server reads the file when it starts.** To change a number, change the file and start the server
  again.
- **It does not start with a line that it does not take.** It names the file, the line and the reason,
  and never goes on with another number.
- The devices hear of a change when they open their mailbox: at once after the restart, since they
  connect anew.

## The settings

A line is `NAME = VALUE`; what follows `#` is a comment. A size is a number of bytes, or one with `K`,
`M` or `G`.

| Setting | On a hub | Meaning |
|---|---|---|
| `listen` | set by the service | The address and TCP port. |
| `folder` | set by the service | Mailboxes, the server's path and its own key. |
| `path` | no | The word with which every path of a request begins, 8 to 64 letters, digits, `-` or `_`; more words after the first open the server too. Without this setting the server makes one. `none`: the server answers everybody. |
| `certificate`, `certificate-key` | no | The certificate of a public CA and its P-256 key. |
| `client-header` | no | Behind a web server on the same machine: the header with the client's address. |
| `mailboxes` | 1024 | Open mailboxes. |
| `connections` | 1024 | Live connections. |
| `handshakes`, `bodies` | 256, 512 | Connections that wait for a request, and uploads at once. |
| `memory` | 64M | Units on their way to connected devices. |
| `disk` | 4G | The disk for the units that wait for devices, an hour at most. |
| `greeting-seconds` | 10 | How long the server waits for a handshake and for the head of a request. |
| `idle-seconds` | 60 | How long it keeps a connection open between two requests. |
| `upload-piece`, `upload-seconds` | 64K, 15 | An upload brings so many bytes at least in each so many seconds. |
| `shares` | no | The most of the mailboxes, the disk, the live connections and the memory that one source may have: a network, a wide one, a provider. Only with `path = none`. |
| `busy-shares` | 1/16 1/8 1/2 | The same for handshakes and uploads: an address, a network, a wide one. |

After a line `[tier N]` come the settings of one [tier](mailbox.md#tiers). Tier 0 is for whoever has no
pass, and a server has others only with `path = none`.

| Setting | On a hub | Meaning |
|---|---|---|
| `packets` | 128 | The longest text or command that waits for a device, in packets of the bus: 1,024 bytes each, from 1 to 128. |
| `room` | 100M | The room of one mailbox for all of them. |
| `speed` | 0 | Bytes a second in and out of what waits in the mailbox; 0 for no bound. |
| `burst` | 0 | Bytes of it at full speed before that. |
| `relay-speed` | 0 | Bytes a second in and out of what is only passed on to a connected device; 0 for no bound. |
| `relay-burst` | 0 | Bytes of it at full speed before that. |

**Images and files** go over a server alone that takes 128 packets: a tier for them needs a high
`relay-speed`, or 0. A tier with fewer packets carries texts and commands.

A share is `1/N`, and each is as large as the one before it, or larger: `1/64 1/16 1/4`. Zero seconds
and a share above the whole are refused.

An example: a server that lets everybody leave texts of about 32 KB.

```text
path = none
[tier 0]
packets = 32
```

## What is not a setting

| What | Why |
|---|---|
| A packet of 1,024 bytes, 128 packets in a transfer | The bus and the protocols of CBB have them; the devices would not understand another number. |
| A unit of 1,280 bytes | Every device and every server count with it. |
| How many empty units hide the length of a thing | The sender adds them; the server knows nothing of it. |
| 1 hour for a unit, 35 days for a mailbox that nobody opens | The devices rely on them. |
| How many requests one address may send in a second | It bounds the work of the processor, whatever else the server holds. |
| 15 minutes for a whole upload, 30 seconds for a write, a ping every 30 seconds | They end what hangs; the bounds that a server of another size needs are above. |
