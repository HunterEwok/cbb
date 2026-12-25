<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The device's side of the server with mailboxes

For engineers who work on the engine. How a device finds the right [server](mailbox.md), what it asks
of it, how long it waits, and what it says when something fails.

| Part | Does |
|---|---|
| `core/src/mailbox/` | The format without I/O: addresses, names, requests, answers, frames, and the units. A program whose system speaks HTTP itself, such as a watch, uses this part alone. |
| `engine/src/mailbox/trust.rs` | Which server a connection takes. |
| `engine/src/mailbox/conn.rs` | One connection: TCP, TLS, requests in HTTP/1.1 one after another. |
| `engine/src/mailbox.rs` | `Client`: each request of the page as a call. |
| `engine/src/mailbox/keeper.rs` | `Keeper`: the owner's mailbox stays open, with one live connection. |

**It carries wrapped bytes.** Nothing here has a key of the group, opens a unit, or derives the secret
of a mailbox: the core does ([Over a server](bus-exchange.md#over-a-server)). `Conn::open` is the one place that
opens a connection to a server.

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
  that harms nothing. Units may arrive twice so, and the bus takes each packet once.
- A body over 64 KiB waits for the server's word for 5 seconds, so a refusal comes before it.
- What has more units than [the mailbox takes](mailbox.md#tiers) is not sent. The number comes from the server,
  with the name of the mailbox and its put token, and from nowhere else.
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
- It tells the engine that the mailbox is open and connected, each unit, with its number when it is kept,
  that everything which lay there has come, and why the connection ended.
- A frame longer than a unit ends the connection and is never in memory.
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
| `unit/too_long` | refused | It has more units than the receiver's mailbox takes; nothing was sent. |
| `server/stopped` | failed | The device ended the connection itself. |

## Tests

`engine/tests/mailbox.rs` runs the client against the real server on one machine, over TLS: a whole
life of a mailbox, connections that break off or fall silent, a restart of the
server, a wrong server, and servers whose answers are none. The fuzz target `mailbox` reads any bytes
as answers ([Differential testing](differential.md)).
