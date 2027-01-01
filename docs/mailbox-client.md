<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The device's side of the server with mailboxes

For engineers who work on the engine. How a device finds the right [server](mailbox.md), what it asks
of it, how long it waits, and what it says when something fails.

| Part | Does |
|---|---|
| `core/src/mailbox/` | The format without I/O: addresses, names, requests, answers, frames, and the units. |
| `engine/src/mailbox/trust.rs` | Which server a connection takes. |
| `engine/src/mailbox/wire.rs` | One connection: TCP, TLS, and [HTTP/2](http2.md) with all requests side by side. |
| `engine/src/mailbox/link.rs` | The way to one server: when there is a new connection, and what goes over which. |
| `engine/src/mailbox/app.rs` | The requests that an app sends in place of a connection ([Over the app](#over-the-app)). |
| `engine/src/mailbox.rs` | `Client`: each request of the page as a call. |
| `engine/src/mailbox/keeper.rs` | `Keeper`: the owner's mailbox stays open, with one live answer. |
| `engine/src/cpb/posts.rs` | What goes to the mailboxes of the others, and how much of it at once. |

**It carries wrapped bytes.** Nothing here has a key of the group, opens a unit, or derives the secret
of a mailbox: the core does ([Over a server](bus-exchange.md#over-a-server)). `Wire::open` is the one place that
opens a connection to a server, and `App` the one that gives a request to an app.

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

## One connection

- **One for everything.** The live answer, what the device puts and erases, the closing of a former mailbox and the
  question what a server takes go side by side over one connection to that server.
- **Handshakes are few.** One begins at least a second after the last one began. There are never more than two
  connections: a second one only while the first, which takes nothing new, brings to an end what it began.
- **A server or a web server may end a connection** and say which requests it still took. The device opens its live
  answer on the next connection and reads the one before to its end, so nothing is missed.
- **Who does what:** one thread reads and one writes. A connection without a request for 30 seconds ends.

### Another network

A connection dies without a word when the device leaves its network or sleeps. The system says so, and nothing looks by
the clock:

| Where | Another network | Waking |
|---|---|---|
| Service on Linux, Docker and OpenWrt; Aurora OS | netlink | A timer that the kernel ends when the clock jumps |
| Service on macOS | The routing socket | IOKit |
| Service on Windows | Notifications about interfaces, addresses and routes | A power notification |
| Service on FreeBSD | The routing socket | FreeBSD tells no program. The network that comes up again says enough. |
| Android | The callback of the default network | The same one, when the system lets the app on the network again |
| HarmonyOS | The callback of the default network | `host.resume` |
| iPhone, iPad | The path that `NWPathMonitor` watches | `host.resume` |
| Apple Watch | The path that `NWPathMonitor` watches, which the app tells with `host.network` | `host.resume` |

- **Only a change counts:** other addresses, another gateway or another way out. A container that starts, a stronger
  signal or a prolonged address is none. Where the system does not say it, the log has one line with its error, and a
  dead connection is found as below.
- **One check.** After a calm of 0.3 seconds, a second at most after the first change, one ping goes to each server. A
  request that comes meanwhile has it sent at once, and waits.
- **Only the answer to that ping counts.** Other bytes may have waited on the device since before the line died.
- **With the answer** the connection stays, and what waited goes over it.
- **Without it** in 5 seconds the connection ends, and what waited goes over a new one: it never left. When requests
  are under way, they have 20 seconds to come to their end where they began, since the line may be slow, and only what
  waited moves. If the device does not have the connection's address any more, 5 seconds are all. Nothing that left goes
  again.
- **The keeper** connects at once, and its waits begin anew at 1 second. A time that the server named still holds, and so
  does the second between two handshakes. A handshake that is under way begins anew.
- **Without a connection,** as on a phone with its exchange off or in no group, nothing goes out.
- **At home** the engine [looks around at once](bus.md#over-the-local-network).

### What a network sees

- **The first message is [that of rustls](cryptography.md#what-is-not-encrypted)**, which tells the connection from that
  of a browser. No field of a request names the program, and all of them are inside the TLS.
- What says nothing of itself has [a random length](mailbox.md#random-lengths), and waits are longer or shorter by chance.
- **It promises no way around a block.** A network can block what begins like rustls, or the server's address or name, and
  see that a connection stays open for days.
- Where the system speaks HTTP itself, as on a watch, the first message is the system's own. Near its iPhone a watch is
  seen with the address of that one.

## Over the app

A watch has no sockets: its system alone speaks to a server, as HTTP. There the app names `requests` in
`EngineConfig.host`, and the engine gives it each request instead of writing it into a connection. Everything else on
this page holds: who asks what, how long it waits, what an answer means.

1. **The engine makes the request** whole and gives it to the app as the event `host_request`: the address, the method,
   the fields and the body. The length of the body is for the system to say.
2. **The app names the server**: with `host.request.server` it hands over the certificates of the one that it reached,
   before anything goes there. The engine checks them as in its own handshake, by the same code. With
   `server/another` the app ends the connection.
3. **The app says how it goes on** with `host.request.answer`: that some of the body left, the status, each piece of the
   answer as it comes, and the end with its reason. A live answer stays open and is read piece by piece.
4. **The engine keeps the times.** When nobody waits any more, it says so (`over`), and the app cancels the request. An
   answer for a request that is over is refused with `host/request`.

- **No status counts before the server was the right one** once. A system names its server only when it opens a
  connection, and not when it goes on with the TLS of an earlier one.
- **What the reader does not take yet** is held up to 1 MiB. Then the call that brings more waits, 10 seconds at most, so
  that the app reads no faster; after that the request ends with `server/cut`.
- **After another network** the live answer ends and is opened anew, as nobody can ask the system whether its connection
  still lives.
- **The system has to trust the server too.** watchOS takes no certificate of the server's own, whatever the app
  says, as long as the app makes no exception for every address, and CBB makes none. So a watch alone reaches a server only when a
  public CA signed its certificate. For another one the app says so, and the person reads `server/certificate`.

## Requests

- **A request goes once.** It goes over another connection, once, only if the server certainly did not take it: the
  server said so. When a connection breaks off in the middle, nobody knows whether the request arrived, and it fails.
- **What a person copies tries at once**, also while the keeper waits before its next try: a new connection, if it is a
  second since the last handshake, and one try. If that fails, it is over.
- **A dead connection is noticed before a request goes.** If nothing moved for 10 seconds, or the machine slept, a ping
  goes first. Without its answer in 5 seconds the request goes over a new connection, since it never left. This costs one more way there
  and back after a silence.
- **Short ones pass long ones.** At most 8 posts are on their way to a server, 4 of them with more than 16 units. The
  bodies take turns, and the system keeps at most 32 KiB for a slow line (on Apple's systems and Windows about 192 KiB).
- **To erase, there is no new connection.** The units come again with the next live answer, and are erased then.
- What has more units than [the mailbox takes](mailbox.md#tiers) is not sent. The number comes from the server,
  with the name of the mailbox and its put token, and from nowhere else.
- An answer over the length that the caller allows is refused, and never read into memory whole.

| Wait | Longest |
|---|---|
| For one address of the server, of 6 at most | 5 s |
| For the TLS handshake at one address; when it fails there, the next one has its turn | 10 s |
| For the next bytes about a request, or until the server takes some of it | 45 s |
| For any sign of life while a request is under way | 30 s |
| Of a post behind others, before it goes nowhere | 20 s |

## The live answer

- The keeper opens the mailbox before each live answer, and once a day while one holds. If that daily
  opening fails, it tries again an hour later.
- It connects again after 1 second, then after twice as long each time, 5 minutes at most. Each wait
  is longer or shorter by up to a quarter, and longer by up to 3 seconds, by chance: many devices of one server do not
  come back in one moment. A live answer that held for a minute starts anew at 1 second. If the server names a time, the
  keeper waits so long, an hour at most.
- When another request opened a connection meanwhile, the keeper uses it at once.
- An app that comes back to the screen connects at once.
- It ends a connection on which nothing came for twice the server's longest pause between pings.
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
| `server/old_http` | failed | The web server at the address speaks no HTTP/2: it refused `h2`, or chose nothing. |
| `server/between` | failed | Something between the two answered, such as a web server. |
| `unit/too_long` | refused | It has more units than the receiver's mailbox takes; nothing was sent. |
| `server/certificate` | refused | The system of this device, a watch, takes no server with a certificate of its own ([Over the app](#over-the-app)). |
| `server/stopped` | failed | The device ended the connection itself. |

## Tests

`engine/tests/mailbox.rs` runs the client against the real server on one machine, over TLS: a whole
life of a mailbox, connections that break off or fall silent, a restart of the
server, a wrong server, and servers whose answers are none. `engine/tests/mailbox/line.rs` counts handshakes and
connections, sends a text beside long transfers on a slow line, and has a server end a connection in every way.
`engine/tests/invite/alone.rs` has a watch without sockets join a computer's group and exchange over the
server, with an app that sends its requests. The fuzz target `mailbox` reads any bytes
as answers ([Differential testing](differential.md)).
