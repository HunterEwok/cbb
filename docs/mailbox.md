<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The server with mailboxes

For engineers who work on the server or on the core that talks to it. This page is the format
between the two: every request and answer over HTTPS, who may do what, how long things are kept, the
limits, the errors, and what the server writes down.

The server passes the packets of the [bus](bus.md) to a device that is connected over the internet, and
keeps them up to an hour for one that sleeps. It stores nothing for good. What it works with is the
**unit**: one packet of the bus under a wrapper, always of the same size. The project's own server
answers everybody. Whoever wants one of their own runs the same program, for one group or for several.
Servers do not talk to each other.

The server holds no key of a group. It reads nothing that it carries and checks no message of the bus. The words MUST, SHOULD,
and MAY are used as in the [protocol](protocol.md#conventions).

## A server's address

A device knows a server by these values:

| Value | Meaning |
|---|---|
| `host` | A DNS name or an IP address. |
| `port` | The TCP port. |
| `path` | The word with which every path of a request begins: 8 to 64 letters, digits, `-` or `_`. Absent for a server that answers everybody. |
| `key` | SHA-256 of the server's public key (the SubjectPublicKeyInfo in DER). Absent for a server whose certificate a public CA signed. |

- A connection is TLS 1.3, with the key exchange X25519MLKEM768 or X25519. ALPN is `h2`: the client
  offers nothing else, and ends a connection without it. There
  are no session tickets and no early data. The client also takes P-256, P-384 and AES-256-GCM, for a web server
  in front that asks for them.
- Without a certificate in its settings a server makes its own P-256 key and certificate at its first start. With a `key`, the client MUST
  compare it, and ignores the certificate's name, dates, and signer. Without one, it
  checks the certificate against the public CAs for `host`.
- **There is no request without this check.** If the key or the certificate is not right, the client
  MUST send nothing, end the connection, and say so. It offers no way to go on, and uses nothing
  that such a server answered.

### The link of a server

The address of a server, as text or as a QR code. `cbb-mailbox link ADDRESS` prints it.

```text
cbb://server?addr=<host:port>&path=<word>&fp=<64 hex digits>
```

| Field | Count | Meaning |
|---|---|---|
| `addr` | one | `host` and `port`, joined by a colon and percent-encoded; an IPv6 address in brackets. |
| `path` | one, or none | `path`, as it is. |
| `fp` | one, or none | `key`, in lower-case hexadecimal. Without it the certificate MUST be one of a public CA. |

- **A link with a `path` is a secret**: whoever has it may use the server. It reads nothing of what the
  server carries. The path is in no log, status or report of an error, on a device or on the server.
- A reader takes at most 512 bytes that begin with `cbb://server?`, after white space at both ends is
  taken off. It refuses a missing `addr`, a field that comes twice, and a value of another form. It
  skips a field that it does not know.
- An address that a person types without `fp`, or that the local network announces, counts as a link
  without `fp`. A key that the network announces MUST NOT be taken as `fp`.

## Requests

Requests are HTTP/2 ([RFC 9110](https://www.rfc-editor.org/rfc/rfc9110),
[RFC 9113](https://www.rfc-editor.org/rfc/rfc9113)). A device has one connection to a server, on which its live
answer and all its requests go side by side. Behind a web server on the same machine this one hears HTTP/1.1
([RFC 9112](https://www.rfc-editor.org/rfc/rfc9112)), one request after another on a connection.

- **Paths** begin with `/cbb/1/`; the `1` is the version of this page. A change that an old reader
  would misread gets a new number.
- **A server with a `path`** has it in front of them: `/WORD/cbb/1/server`. The server compares it in
  constant time before it looks at anything else.
- **Whoever does not name the path** gets the bare status that any web server answers with, `404` for a
  request and `400` for what is none: no body, and no word of this page.
- **Names, numbers and tokens** are lower-case hexadecimal of a fixed length, so each has
  one spelling.
- **Structured bodies** are one CBOR map in the project's [profile](protocol.md#conventions), type
  `application/cbor`. A reader ignores a key it does not know. Everything else is opaque bytes, type
  `application/octet-stream`. The type is always named: without it Apple's systems keep an answer back
  to guess it, and a live connection would bring nothing.
- **A request's body** needs `Content-Length` and is not empty where one is expected. The server
  refuses `Transfer-Encoding` in a request.
- **Checks come before the body.** The server checks the form, the right, the size and the room, and
  only then takes the body. When it refuses before the body, it answers and ends that request alone. In HTTP/1.1 it
  throws away what still comes for at most 2 s, and closes the connection.
- **A long request holds up no short one.** On one connection the bodies take turns, in pieces of 16 KiB at most.
- **At the end of a connection** the server says which request was the last that it took (`GOAWAY`), and brings
  those to their end. A client asks again only what the server certainly did not take.
- **Every answer** has `Cache-Control: no-store`. The server sets no cookies and follows no
  `Origin`.

| Request | Who | Does |
|---|---|---|
| `GET /cbb/1/server` | anyone | Says what the server takes. |
| `PUT /cbb/1/box/NAME` | owner | Opens the mailbox, or prolongs it. |
| `DELETE /cbb/1/box/NAME` | owner | Closes it, with everything in it. |
| `GET /cbb/1/box/NAME/live` | owner | *live*: an open connection on which the owner gets everything. |
| `POST /cbb/1/box/NAME/units` | putter | *put*: keeps units, or only passes them on. |
| `DELETE /cbb/1/box/NAME/units/NUMBER` | owner | *erase*: removes every unit up to this one. |

### Random lengths

TLS hides what is said, and not how long it is. So nothing here has the same length twice, except by chance:

| What | Gets |
|---|---|
| The body of a put | 0 to 1,279 bytes after its last unit, always fewer than a unit. The server throws them away. |
| A request without a body, and every answer | The header `CBB-Pad` with 0 to 255 characters. |
| Units on a live answer | A ping of up to 1,279 bytes after them. |
| A ping while nothing comes | 0 to 255 bytes, after a pause of 20 to 40 s. |
| A ping of HTTP/2, and the answer to it | A frame of 0 to 255 bytes after it ([Pings](http2.md#pings)). |

A reader MUST take each of these with any length, also with none. The server's shares and speeds count units and
not these bytes. They hide the length of one text, and not that much or little goes.

The answer of `GET /cbb/1/server`, which also serves to measure the response time:

| Key | Field | Meaning |
|---|---|---|
| 1 | tiers | An array of the server's [tiers](#tiers), the lowest first. |

## Who may do what

Every right is a token in the header `Authorization: Bearer TOKEN`. The server compares tokens in
constant time and keeps only the SHA-256 of a token that it has to remember.

### The owner and the putters

The owner of a mailbox makes one **secret** of 32 random bytes. The rest follows from it:

| Value | Made by | Length |
|---|---|---|
| `NAME` | HMAC-SHA256 with the secret as the key over `cbb mailbox name v1` | 32 bytes |
| put token | HMAC-SHA256 with the secret as the key over `cbb mailbox put v1` | 32 bytes |

- **The owner's token is the secret itself.** The server computes the name from it and compares. So
  the mailbox belongs to whoever has the secret, from the first request on. Nobody can take the name
  first, and a server that lost its disk still knows the owner.
- **A putter's token is the put token**, which the owner gives to the members with the name. It
  cannot read, erase, or close anything.
- The server MUST NOT write the secret anywhere. It keeps the SHA-256 of the put token from the
  opening on.
- **A put token is not changed.** A device that wants another opens another mailbox, gives out its
  name and token, and closes the old one. A closed mailbox opens again only with its secret, so an
  old token brings nothing back.
- **Whoever has the put token can fill the whole mailbox**. A device that was removed can do it too. The server cannot tell it from the others, and what is full refuses the new. The
  owner's only remedy is a new mailbox.

An example, with a secret of the bytes 0 to 31:

```text
NAME       442cef847fe2af98d1872a340d0b95d76912a6109797c9a74d4b8c0de87043af
put token  2e1a41e3dd78f773a8a1e6b016ef4cb21afd7680d01d17de4836fd7fc5673199
```

A request with a token that is not right, and one to a mailbox that is not open, get the same
answer, `access/refused`. Only the proven owner learns that the mailbox is not open
(`mailbox/closed`).

### Whom a server answers

| Server | Answers | Its numbers |
|---|---|---|
| With a path, as `cbb-mailbox` is without settings | Whoever has the link. | The first column of the tables below, without shares of a source: they are few and trusted. |
| With `path = none` | Everybody. | The second column. |

- The server makes its path at its first start, 32 random hexadecimal digits, and keeps it in its folder.
- **A device that was removed from its group knows the path.** It can use the room of the server, and
  read nothing. `cbb-mailbox new-path` has the next start make another path. The old one goes on
  opening the server, for the devices that sleep, until the file `path.old` in the server's folder is gone.
- **The path keeps strangers out, and hides the server only behind a web server** on port 443 with a
  site and a certificate of a public CA of its own. With the server's own certificate whoever connects
  sees that this is no web site.

### Tiers

What a mailbox may hold is its **tier**. The server's [settings](mailbox-settings.md) say what each
tier allows:

| Key | Field | With a path | With `path = none` |
|---|---|---|---|
| 0 | the number of the tier | 0 | 0 |
| 1 | the longest transfer of the bus that is kept, in data packets, 128 at most | 128 | 64 |
| 2 | the room for all units together, in bytes | 100 MiB | 4 MiB |
| 3 | bytes a second in and out of what is kept; absent if not bounded | none | 64 KiB |
| 4 | bytes of it at full speed before that | none | 4 MiB |
| 5 | bytes a second in and out of what is only passed on; absent if not bounded | none | 64 KiB |
| 6 | bytes of it at full speed before that | none | 4 MiB |

- **No device knows these numbers by itself.** The owner of a mailbox hears them at each opening and
  gives the first one to the members with the name and the put token. A sender without it has no
  mailbox to send to, and sends directly alone. It does not send a longer transfer, and says so to
  the person.
- One put keeps as many units as key 1 says and 4 more, for the line and the card of a sender that the
  receiver does not know yet. Over that the answer is `tier/refused`.
- A sender may hold an old number for a while after a change. The server refuses what is too large
  then, and nothing of it is kept.
- **Opening decides the tier**, each opening anew: a server gives tier 0 to whoever shows nothing. The pass that gives a higher one is
  not written yet. What lies in the mailbox already stays until its life ends, also
  after the settings changed.
- Tier 0 of such a server is off until a setting turns it on. While it is off, the answer to an
  opening is `access/pass`. The [shares](#shares-of-a-source) of a source bound tier 0.
- What is only [passed on](#put) may have 132 units in one request in every tier: there a tier bounds the
  speed, no more. Images, files and long rows of transfers go over a server alone whose tier has 128
  packets; [the devices](bus-exchange.md#over-a-server) see to that.
- The tier is the mailbox's, so a sender meets the tier of the receiver. What a higher tier of this
  server allows is refused with `tier/refused`, and what no tier allows with `request/too_large`.
- **A server has few tiers, at most eight**, because the number on a pass tells its holders apart.

## A mailbox

### Opening and closing

`PUT /cbb/1/box/NAME` has no body. The mailbox is then open for 35 days, and each further opening
starts the 35 days anew. A device opens its mailbox at each start, and once a day while it runs.
The answer is the map of its [tier](#tiers). When the time is over, the mailbox goes with everything
in it. Closing does the same at once and answers `204`.

### Live

`GET /cbb/1/box/NAME/live` answers `200` with a body that does not end. The body is a row
of frames: a length of 4 bytes, big-endian, then a CBOR map of that length.

| Key 0 | Frame | Other keys | Meaning |
|---|---|---|---|
| 1 | `ready` | 1 the most seconds between two pings | The first frame. |
| 2 | `unit` | 1 the number of the unit, if it is kept; 2 its bytes | One unit. |
| 3 | `all` | none | Everything that lay in the mailbox has come. What follows is new. |
| 4 | `ping` | 1 bytes that say nothing | The connection lives. |
| 5 | `end` | 1 why: 1 another connection, 2 the mailbox closed, 3 the server stops | The last frame. |

- **First comes what lies there**, in the order in which it arrived, then `all`, then each new unit
  as it is put. Nothing is missed between the two, and nothing overtakes what came before it.
- **A kept unit stays until the owner erases it**, because a connection can break in the middle. Each
  new connection brings everything that still lies there, so the same unit can come twice: the bus
  takes each packet once. A unit whose life ends before its turn does not come.
- **The numbers grow** from unit to unit, also over a restart of the server and a closing of the mailbox.
- **One connection for a mailbox.** A new one takes the place of the old, which gets `end`. A phone
  that changed its network is not kept out by its own dead connection.
- A kept unit waits on the disk for its turn, and only its bytes on their way are in memory. If there
  is no memory for them, it comes a little later.
- **A short transfer does not wait for a long one.** What is only passed on waits in two rows, one for transfers of
  up to 16 units and one for longer ones, and the two take turns.
- A ping comes after 20 to 40 s without another frame. A client that hears nothing for 80 s connects anew.
- Units that were only passed on and still waited are gone when the live answer ends.

### Put

`POST /cbb/1/box/NAME/units` gives its body to the mailbox: one unit after another, 1 to 132 of them. The
server knows of a unit its mailbox, its life, its number and its bytes. It does not know which device
put it, what it is, or which units belong together.

- **`CBB-Life`** is required: for how many seconds the server keeps these units, up to 1 hour. It is the
  real life of the thing that they carry, because the server throws away what is over.
- **With the life 0 the units are only passed on.** They go to the owner's connection as they come and are
  written down nowhere. If the owner is not connected, the answer is `mailbox/away`; if too much waits
  for a slow owner, `mailbox/busy`. The rest is dropped then.
- **All of them have room, or none.** The server takes the room for the whole body before it reads any of
  it. So a transfer whose packets go in one request is refused whole.
- **The answer is a map**: 0 the number 1 if the owner is connected now, else absent. It says that the
  units are kept or on the owner's connection, and not that the owner has read them.
- **A put that breaks off** leaves the units that came whole. They stay until their life ends, the sender
  puts all of them again, and the bus takes each packet once. If the life ends during the upload, the
  answer is `unit/over`.

| | Unit |
|---|---|
| Life of a unit | 1 second to 1 hour |
| Most units of one put, and the room in a mailbox | of the [tier](#tiers) |
| The units of a put count for at least | 4 KiB |
| After a restart of the server | gone |

### What is in a unit

A unit carries one packet of the bus as it is, or a few short messages of the bus that leave together. The
sender puts a wrapper around them, so that the server does not see their headers, numbers and lengths.

```text
unit    = 2 ‖ salt (32) ‖ ChaCha20-Poly1305(inside), with the first byte as associated data
key, nonce = HKDF-SHA256(key of the receiver's card, salt, "cbb mailbox unit"), 32 and 12 bytes
inside  = the sender's device ID (32) ‖ kind (1) ‖ content (1,198)

kind 0, whole messages: for each  what (1) ‖ length (4) ‖ bytes, then zeros
        what is 1 for a message of the bus, 2 for the card of the sender
kind 1, a share of one longer message:
        ID of the message (8) ‖ which share (1) ‖ how many (1) ‖ bytes (1,188)
```

| | |
|---|---|
| Bytes of a unit | 1,280 |
| Units of a put that stays | 1, 2, 4, 8, 16, 32, 64 or 128; or the most that the tier takes |
| Shares of one message | 132 at most |

**The wrapper proves nothing, it only hides from the server.** Every device of the group has the key, which
the receiver gives out with its [card](bus-exchange.md#over-a-server). Who sent a message, and what is in it, the bus
proves.

**A data packet of the bus, with 1,073 bytes, always fits.** Longer are only messages that the bus does not cut
itself: the announcement of a session, its answer, and what the host says of the group. These go in
shares, all in one request. The receiver gives the bus nothing of such a message before it has every
share, holds 8 unfinished ones at most, and drops one to which nothing came for 30 seconds.

**Empty units hide the length.** For what stays in the mailbox the sender adds units with nothing inside, up to
the next number of the table. The server learns that a text has between 33 and 64 packets, and not
that it has 41. What is only passed on has none: it lies nowhere. The server neither knows of empty
units nor checks them.

### Erase

`DELETE /cbb/1/box/NAME/units/NUMBER` removes every unit up to this number, 16 hexadecimal digits: the owner
takes them in their order. The answer is `204`, also when none is there: an owner that repeats it, or
comes after the end of a life, has what it wants.

### Time

- **The server says nothing of time** but the `Date` of HTTP, and no client compares its clock with
  the server's. How old a thing is, the devices tell each other over the bus.
- A life counts from the arrival of the put's first line, by a clock that runs on while the machine
  sleeps. The life of a mailbox goes on across a restart by the system's date. If the date went back, the
  server counts nothing for the stop.
- A unit whose life ended is not given out, also before it is deleted.

## Limits

| What | Limit |
|---|---|
| Mailbox | 35 days after the last opening |
| Units not kept that wait for one owner | 2 MiB |
| The head of a request | 8 KiB, all there within 10 s |
| Requests at once on one connection | 64 |
| Bytes of a body that the server did not take yet | 256 KiB for a request, 1 MiB for a connection |
| TLS handshake | 10 s |
| Body in each direction | 64 KiB in every 15 s, and all of it within 15 minutes |
| Connection between two requests | 60 s |
| A write that a client does not read | 30 s |

These differ between a server with a path and one for everybody, and the [settings](mailbox-settings.md) change them:

| What | With a path | With `path = none` |
|---|---|---|
| Disk for the units | 4 GiB | 32 GiB |
| Mailboxes | 1,024 | 100,000 |
| Live connections | 1,024 | 16,384 |
| Units that wait in memory, in all | 64 MiB | 512 MiB |

**What is full refuses the new.** The server never drops one owner's mailbox, unit, or connection to
make room for another. A refused request leaves nothing behind.

**The number of senders has no limit of its own**, because a group may have 65,535 devices. Instead
a small put counts for more than it is ([Put](#put)). A mailbox of 4 MiB has room for 1,024 short texts, or
for about 50 of the longest that its tier takes; one of 100 MiB for 25,600 or about 620. While a device moves
to another mailbox, it has two: 1,024 mailboxes are enough for 500 devices.

Without a free file handle the server waits a moment and accepts again.

## Shares of a source

Nobody may take everything. What a request costs is charged to its source, at each level at once,
and refused if one level has no room. The levels are those of [the servers'
budget](relay-budget.md#payers).

| What is charged | Address | Network | Wide network | Provider (IPv6) | All |
|---|---|---|---|---|---|
| **Lasting**: open mailboxes, bytes on the disk, live connections, waiting bytes | as its network | 1/64 | 1/16 | 1/4 | the total in the table of the server |
| **Short**: handshakes and connections that wait for a request | 1/16 | 1/8 | 1/2 | 1/2 | 256 |
| **Short**: bodies on their way | 1/16 | 1/8 | 1/2 | 1/2 | 512 |

- **Lasting shares are not for a server with a path.** There nothing lasting begins without the link or a put
  token, so its totals are enough. The short shares hold on both. A connection for which none is
  free after an answer is closed. A connection with a live answer on it waits for nothing and needs none.
- A mailbox is charged to the source that opened it last, and a put to the source that sent it. The charge
  of a put ends with its last unit. After a restart a mailbox counts in the total alone, until it is
  opened anew.
- **Work** has a price too: 4 units for a handshake and for opening or closing a mailbox, which the
  server writes to the disk before it answers, 1 for every other request. An address earns 64 units a second and saves
  up to 1,536, a network 256 and 4,096, a wide network 1,024 and 8,192, a provider 2,048 and 16,384.
- Filling such a server takes 16 wide networks, or 4 providers of IPv6.
- Behind a web server on the same machine, the server takes the source from the header that its
  settings name, and only from a connection over loopback. Requests whose source is not known pay
  together as one network.

## Errors

An error is a map, with a status of HTTP that fits it. The client goes by the code.

| Key | Field | Meaning |
|---|---|---|
| 0 | code | From the table below. |
| 1 | kind | 1 refused, 2 failed, 3 unavailable, 4 bug: the kinds of [the app API](api.md#messages). |
| 2 | message | A short English sentence. |
| 3 | details | The cause and its chain, in debug mode only. |
| 4 | wait | After how many seconds to try again; also in `Retry-After`. |
| 5 | report | For a bug: the number under which it stands in the server's log. |
| 6 | tier | For `tier/refused`: the number of the lowest tier that allows it. |

| Code | Status | Kind | When |
|---|---|---|---|
| `request/malformed` | 400 | refused | The request does not have the form of this page. |
| `request/no_length` | 411 | refused | A body without `Content-Length`. |
| `request/too_large` | 413 | refused | The body has more than 132 units. |
| `request/slow` | 408 | failed | The headers or the body did not come in time. |
| `request/unknown` | 404 | unavailable | No such path, method, or version. |
| `access/refused` | 403 | refused | The token is not right, or the mailbox is not open. |
| `access/pass` | 403 | refused | Opening without a pass is off. |
| `tier/refused` | 403 | refused | The mailbox's tier does not keep so many units of one put. |
| `mailbox/closed` | 404 | refused | The owner is proven, and the mailbox is not open: open it. |
| `mailbox/away` | 409 | failed | The owner is not connected, and the units had no life: they are dropped. |
| `mailbox/busy` | 429 | failed | Too much waits for the owner, and the units had no life: they are dropped. |
| `mailbox/full` | 507 | failed | The mailbox has no room for all units of the put. |
| `unit/over` | 409 | refused | The life ended during the upload. |
| `share/full` | 429 | failed | The source has its share; others still have room. |
| `server/full` | 503 | failed | The server has no room for anybody. |
| `server/stopping` | 503 | failed | The server is about to stop. |
| `server/broken` | 500 | bug | An error that nobody expected, such as a disk that failed. |

- An unexpected error keeps its code and gets a report number, and never turns into another.
- A status without such a map comes from something in between: the client tries again.
- A client that repeats a request after `wait`, or without one, waits longer each time.

**Debug mode** follows the build: on in a debug build, off in a release. `CBB_DEBUG=1` or `0` in the
server's environment overrides it. It adds the details to the errors in the answers and a line for
each request to the log. The cause of an error of the server is in the log in both modes.

## What the server writes down

| Where | What |
|---|---|
| **Disk** | Of a mailbox: its name, the hash of its put token, its tier, the end of its life. The bytes of the units that wait, in one file. Also the server's own key, its path and its clock. |
| **Memory only** | Of a unit that waits: its mailbox, its number, which holds the time of its arrival, the end of its life, its place in the file. Units that are only passed on, sources and their shares, live connections. |
| **Log** | Start, stop, and settings. Errors of the server with code, place in the source, and cause. Once an hour: that the disk itself has no room; how often each limit refused, without saying whom; the number of mailboxes and the bytes in use. |
| **Log, debug mode** | Also of each request: the operation, the size, the status, and how long it took. |

**Never in the log**, in debug mode either: an address of a client, a name of a mailbox, an
ID, a token, the path of the server, or any byte of a body. A web server in front of this one
MUST keep no access log for its requests.

Files are readable by the server's own user alone. The disk by itself opens no mailbox: it has no
secret and no put token, and nothing there says whose a unit is. The place of a unit whose life ended is
free for the next one, and the file is empty at each start.

## What the server can see

**In a person's words:** the server carries packets that it cannot read. It sees from which addresses and when your
devices connect, for which mailbox packets come, how many there are and until when to keep them. It does
not know what is inside or what the devices are called.

- **Addresses** of whoever connects, so their provider, roughly the town, and who shares a router; when
  each device is connected and when not; from which address something came for which mailbox, and when
  it was fetched. So it can work out which mailboxes belong together.
- **The life** of the units and **how many** come in one request: for what stays, one of the numbers above.

**Nothing says what a unit is or who sent it, and something can be guessed:** a life of 10 seconds
looks like a command; units for several mailboxes in one moment, from one address, like a copied text;
a long row that is passed on, like an image or a file. It does not see names, the keys of devices, or
what is in a unit.

A server that lies can drop, delay or repeat what it carries, and say that nobody is connected. It
cannot change or make a message of the bus, and the bus takes each once. What came too late the core refuses.
