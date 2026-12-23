<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The device's side of the server with mailboxes

For engineers who work on the engine. How a device finds the right [server](mailbox.md), what it asks
of it, how long it waits, and what it says when something fails.

| Part | Does |
|---|---|
| `core/src/mailbox/` | The format without I/O: addresses, names, requests, answers, frames. A program whose system speaks HTTP itself, such as a watch, uses this part alone. |
| `engine/src/mailbox/trust.rs` | Which server a connection takes. |
| `engine/src/mailbox/conn.rs` | One connection: TCP, TLS, requests in HTTP/1.1 one after another. |
| `engine/src/mailbox.rs` | `Client`: each request of the page as a call. |
| `engine/src/mailbox/keeper.rs` | `Keeper`: the owner's mailbox stays open, with one live connection. |

**It carries sealed bytes.** Nothing here has a key of the group, opens an item, or derives a secret
of a mailbox or a place. The engine keeps the device's mailbox open with it at
[a hub](bus-group.md#the-hub); no exchange goes over it yet ([On the bus](bus.md#not-built)).

## The right server

- **With a key** in the address, the server's public key must have that SHA-256. Its certificate
  counts for nothing else.
- **Without one**, the certificate must be signed for the host by a CA of the system:

| System | Its CAs |
|---|---|
| macOS, iOS, Windows | The system's own check. |
| Linux, FreeBSD | The CA bundle of the distribution. |
| Android, HarmonyOS | The system's bundle or its folder of CAs. |
| Any, with `SSL_CERT_FILE` | The file that it names. |

- The check is in the handshake. With another server it fails with `server/another`, and no request
  goes out.

## Requests

- A client asks over one connection, one request after another, and uses it again for 50 seconds.
- When a connection turns out to be dead, the client connects again and repeats the request once, if
  that does what asking once does. It never repeats by itself a message, a copy of a group that names
  the one it replaces, or a note. After `server/cut` nobody knows whether such a one arrived: for a
  copy or a note, the place says so.
- A body over 64 KiB waits for the server's word for 5 seconds, so a refusal comes before it.
- An item that breaks off goes on from its last byte. After three tries in a row that brought less
  than 4 KiB, the device gives up.
- An answer over the length that the caller allows is refused, and never read into memory whole.

| Wait | Longest |
|---|---|
| For one address of the server, of 6 at most | 5 s |
| For the TLS handshake | 10 s |
| For the next bytes of the server, or until it takes some | 45 s |

## The live connection

- The keeper opens the mailbox before each connection, and once a day while one holds. If that daily
  opening fails, it tries again an hour later.
- It connects again after 1 second, then after twice as long each time, 5 minutes at most; each wait
  is longer or shorter by up to a quarter, by chance. A connection that held for a minute starts anew
  at 1 second. If the server names a time, the keeper waits so long, an hour at most. A change of the
  network or of the entry connects at once.
- It ends a connection on which nothing came for two and a half times the server's ping.
- It tells the engine that the mailbox is open, that messages arrive now, each message, that something
  new is kept, and why the connection ended.
- The log says each reason once, not at every try, and names no mailbox.

## Errors

An error of the server keeps its [code](mailbox.md#errors), its sentence, and its details. The device's
side has codes of its own:

| Code | Kind | Meaning |
|---|---|---|
| `server/unreachable` | failed | No connection came about. |
| `server/another` | refused | The key or the certificate is not the right one. |
| `server/cut` | failed | The connection broke off before the answer was there. |
| `server/unread` | failed | The answer has no form that this version knows. |
| `server/between` | failed | Something between the two answered, such as a web server. |
| `server/stopped` | failed | The device ended the connection itself. |

## Tests

`engine/tests/mailbox.rs` runs the client against the real server on one machine, over TLS: a whole
life of a mailbox and of a group's place, connections that break off or fall silent, a restart of the
server, a wrong server, and servers whose answers are none. The fuzz target `mailbox` reads any bytes
as answers ([Differential testing](differential.md)).
