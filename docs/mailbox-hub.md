<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The server on a hub

For engineers who work on the service, the server or the installers. How a [hub](bus-group.md#the-hub)
runs the [server with mailboxes](mailbox.md), who may speak with it, and what it can reach on the
computer.

A hub runs on Linux, OpenWrt among it, on macOS and on FreeBSD. A Windows computer is none: `cbb global hub`
refuses there with `hub/system`, and a computer that was a hub removes what its server kept and tells the
others that it is none any more (`member/src/hub/nowhere.rs`). In WSL, Windows' own Linux, a hub runs only
with a port that Windows forwards there, or with mirrored networking (Windows 11 22H2 or later). It ends
with WSL, which Windows stops soon after nobody uses it.

The server is a library, `mailbox/`. The program `cbb-mailbox` runs it on the project's servers, which are
Linux on x86-64 and arm64. On a hub `cbb hub-server` runs it (`member/src/hubserver.rs`), and the
service tells it what to do (`member/src/hub.rs`).

**It is a program apart, of a user of its own.** Strangers reach it from the internet, and the service
holds the device's keys and the clipboard. Whoever broke into the server would get the wrapped packets
that it keeps, and nothing of the service.

## Its user, folder and socket

| System | User | Folder | Runs | Socket |
|---|---|---|---|---|
| Linux | `cbb-hub` | `/var/lib/cbb-hub` | `cbb-hub@.service`, started by the connection of the service | `/run/cbb-hub.sock`, of the user `cbb` alone |
| OpenWrt | `cbb-hub` | `/etc/cbb/hub` | the procd instance `hub` | `/var/run/cbb-hub/hub.sock` |
| FreeBSD | `cbb-hub` | `/var/db/cbb-hub` | the rc.d service `cbb_hub` | `/var/run/cbb-hub/hub.sock` |
| macOS | `_cbb-hub` | `/Library/Application Support/cbb-hub/data` | the LaunchDaemon `tools.cbb.hub` | `/Library/Application Support/cbb-hub/hub.sock` |

- The installers make the user, the folder and the service. `cbb service -hub-socket PATH` connects
  there when the computer becomes a hub. On a computer that is no hub nothing listens on the internet.
- `cbb hub-server -for USER [-dir DIR] [-socket PATH] [-log FILE]` is that program. `USER` is the
  service's user. Without `-socket` its standard input is the connection, which systemd has accepted, and
  without `-dir` its folder is the one that systemd made (`STATE_DIRECTORY`).
- **Two locks on the socket.** Its folder, or on Linux the socket itself, lets in the service's
  account only, or on OpenWrt, FreeBSD and macOS the group `cbb`. Then the server asks the system who
  is at the other end and ends the connection of anybody but the service's user.
- **The folder is the server's own.** The service can neither name another nor empty it, so it asks the
  server to do that when the device leaves its group.

## Without a second user

A rootless install, a container, and a `cbb service` started by hand have no second user. There the
service starts the server as a second process of `cbb`, with the service's user and a folder in the
service's own. What keeps that process from the service's files:

| System | What is closed to the second process |
|---|---|
| Linux with Landlock (5.13 or later) | Files outside the server's folder, and the memory of other processes. From 6.7 also TCP connections to others and every port but its own; from 6.12 also signals to other processes. |
| Linux without Landlock, FreeBSD, macOS | Nothing. Whoever broke into the server could read the device's keys. |

- The process closes itself before it opens its port, with one thread, and cannot open again
  (`mailbox/src/confine.rs`). The log says how far it is closed.
- `cbb global` tells the person that the server runs as the user of the service, and whether its files
  are closed to it.
- On Linux the server of a user of its own closes itself the same way. On macOS and FreeBSD only the rights
  of that user hold it: it can read what every user of the computer can.

## What the two say

The two speak over the socket, or over the standard input and output of the second process, in the
frames of [live](mailbox.md#live): a length of 4 bytes, then a CBOR map. Key 0 says which:

| Key 0 | From | Other keys | Meaning |
|---|---|---|---|
| 1 `start` | service | 1 address and port to listen on, 2 folder, 4 SHA-256 of the entry, 5 whether the log has the details of debug mode | The first frame. A server with a folder of its own takes no notice of key 2. |
| 2 `entry` | service | 1 SHA-256 of the entry | From now on this one is taken, and no other. |
| 3 `ready` | server | 1 port, 2 `key`, 3 whether the files of others are closed to it | It listens. |
| 4 `taken` | server | none | The new entry holds; the service gives it out only now. |
| 5 `state` | server | 1 mailboxes, 2 bytes on the disk, 3 live connections | Once a minute, for the screens. |
| 6 `failed` | server | 1 an [error](mailbox.md#errors), always with its details | It cannot start or go on. |
| 7 `erase` | service | none | Instead of `start`, to a server with a folder of its own: empty it, but for the settings. |
| 8 `erased` | server | none | The folder is empty. |

- What the server may hold is in no frame: it reads its [settings](mailbox-settings.md) from its folder.
- When the connection ends, the server stops listening. It never serves without the service.
- After an error the service connects or starts it again, 1 second later and up to 5 minutes.
- The server learns nothing of the group: no member, no removal, no number.
- The hub's core has a mailbox like every other device and reaches it over HTTPS.

## Why it stopped

The service writes each failure of its server to its log in every mode, with the code, the place and
the cause. The person sees a short text; in debug mode the details stand beside it. The server's own
log is with the [other logs](reference/devices.md#files-and-logs).
