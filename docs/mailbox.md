<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The server with mailboxes

For engineers who work on the server or on the core that talks to it. This page is the format
between the two: every request and answer over HTTPS, who may do what, how long things are kept, the
limits, the errors, and what the server writes down.

The server passes sealed messages between devices that meet over the internet, and keeps sealed
items for a device that sleeps. A **hub** is a computer, router, or board of the group with a public
address, and serves this one group. The project's own servers serve many. Servers do not talk to
each other.

The server holds no key of a group, on a hub either: there the core beside it is the member. It
reads nothing that it carries and checks no message of the [bus](bus.md). The words MUST, SHOULD,
and MAY are used as in the [protocol](protocol.md#conventions).

## A server's address

A device knows a server by three values:

| Value | Meaning |
|---|---|
| `host` | A DNS name or an IP address. |
| `port` | The TCP port. |
| `key` | SHA-256 of the server's public key (the SubjectPublicKeyInfo in DER). Absent for a server whose certificate a public CA signed. |

- A connection is TLS 1.3, with the key exchange X25519MLKEM768 or X25519 and ALPN `http/1.1`. There
  are no session tickets and no early data.
- A hub makes its own P-256 key and certificate at its first start. With a `key`, the client MUST
  compare it, and ignores the certificate's name, dates, and signer. Without one, it
  checks the certificate against the public CAs for `host`.
- **There is no request without this check.** If the key or the certificate is not right, the client
  MUST send nothing, end the connection, and say so. It offers no way to go on, and uses nothing
  that such a server answered.

### The link of a hub

The address of a hub. The hub and every member show it as text and as a QR code.

```text
cbb://hub?addr=<host:port>&fp=<64 hex digits>
```

| Field | Count | Meaning |
|---|---|---|
| `addr` | one | `host` and `port`, joined by a colon and percent-encoded; an IPv6 address in brackets. |
| `fp` | one, or none | `key`, in lower-case hexadecimal. Without it the certificate MUST be one of a public CA. |

- The link is no secret and gives no right. A new host scans, pastes, or types it to read the copy
  of the group.
- A reader takes at most 512 bytes that begin with `cbb://hub?`, after white space at both ends is
  taken off. It refuses a missing `addr`, a field that comes twice, and a value of another form. It
  skips a field that it does not know.
- An address that a person types without `fp`, or that the local network announces, counts as a link
  without `fp`. A key that the network announces MUST NOT be taken as `fp`.

## Requests

Requests are HTTP/1.1 ([RFC 9110](https://www.rfc-editor.org/rfc/rfc9110),
[RFC 9112](https://www.rfc-editor.org/rfc/rfc9112)). A connection carries one request after another.

- **Paths** begin with `/cbb/1/`; the `1` is the version of this page. A change that an old reader
  would misread gets a new number.
- **Names, places, tags, IDs and tokens** are lower-case hexadecimal of a fixed length, so each has
  one spelling.
- **Structured bodies** are one CBOR map in the project's [profile](protocol.md#conventions), type
  `application/cbor`. A reader ignores a key it does not know. Everything else is opaque bytes, type
  `application/octet-stream`.
- **A request's body** needs `Content-Length` and is not empty where one is expected. The server
  refuses `Transfer-Encoding` in a request.
- **An ID in a header** stands in double quotes, as `ETag` wants it.
- **Checks come before the body.** The server checks the form, the right, the size and the room, and
  only then reads the body. A client SHOULD send `Expect: 100-continue` with a body over 64 KiB.
  When the server refuses before the body, it answers, throws away what still comes for at most 2 s,
  and closes the connection.
- **Every answer** has `Cache-Control: no-store`. The server sets no cookies and follows no
  `Origin`.

| Request | Who | Does |
|---|---|---|
| `GET /cbb/1/server` | anyone | Says what the server takes. |
| `PUT /cbb/1/box/NAME` | owner, with an entry on a hub | Opens the mailbox, or prolongs it. |
| `DELETE /cbb/1/box/NAME` | owner | Closes it, with everything in it. |
| `GET /cbb/1/box/NAME/live` | owner | *live*: an open connection for what others send. |
| `POST /cbb/1/box/NAME/live` | putter | *send*: passes one message to the owner, or drops it. |
| `PUT /cbb/1/box/NAME/items/SLOT/TAG` | putter | *put*: keeps one item. |
| `GET /cbb/1/box/NAME/items` | owner | *get*: lists what is kept. |
| `GET /cbb/1/box/NAME/items/SLOT/TAG` | owner | *get*: one item. |
| `DELETE /cbb/1/box/NAME/items/SLOT/TAG` | owner | Drops one item. |
| `PUT /cbb/1/group/PLACE` | keeper; an entry makes the place | *group put*: keeps the copy of the group. |
| `GET /cbb/1/group/PLACE` | who knows the place | *group get*: the copy and its notes. |
| `PUT`, `DELETE /cbb/1/group/PLACE/began` | mover | The note that a move began. |
| `PUT /cbb/1/group/PLACE/used` | mover | The note that the recovery key was used, in place of the copy. |

The answer of `GET /cbb/1/server`, which also serves to measure the response time:

| Key | Field | Meaning |
|---|---|---|
| 0 | entry | 1 if opening needs an entry; else absent. |
| 1 | tiers | An array of the server's [tiers](#tiers), the lowest first. |
| 2 | group | The largest copy of a group, in bytes. |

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
  cannot read, list, drop, or close anything.
- The server MUST NOT write the secret anywhere. It keeps the SHA-256 of the put token from the
  opening on.
- **A put token is not changed.** A device that wants another opens another mailbox, gives out its
  name and token, and closes the old one. A closed mailbox opens again only with its secret, so an
  old token brings nothing back.
- **Whoever has the put token can fill the whole mailbox**, in every slot. A device that was removed
  can do it too. The server cannot tell it from the others, and what is full refuses the new. The
  owner's only remedy is a new mailbox.

An example, with a secret of the bytes 0 to 31:

```text
NAME       442cef847fe2af98d1872a340d0b95d76912a6109797c9a74d4b8c0de87043af
put token  2e1a41e3dd78f773a8a1e6b016ef4cb21afd7680d01d17de4836fd7fc5673199
```

A request with a token that is not right, and one to a mailbox that is not open, get the same
answer, `access/refused`. Only the proven owner learns that the mailbox is not open
(`mailbox/closed`).

### The entry to a hub

Strangers find a hub, so it lets only the devices of its group open mailboxes and make places.

- The **entry** is 32 random bytes, the same for all devices of the group. An opening carries it in
  the header `CBB-Entry`.
- The core on the hub makes it and gives it to the members over the bus. It is a member itself, so
  no person carries a code, and no other device can make an entry.
- The server takes the present entry alone. When the core makes a new one, the old one is refused
  from that moment on.
- The core learns of a removal by the address generation in the settings, which come from the host.
  It MUST make a new entry after each one, and after the group got a new host, once it has taken the
  new group state. It gives the entry only to a device that it met under that state. So a removed
  device cannot come back.
- Mailboxes that are open stay so until their time ends, and all their other requests need no entry.
- The entry is in no copy of the group. A new host that has not met the hub yet shows a
  [place](#the-copy-of-the-group) instead.

### Tiers

What a mailbox may hold is its **tier**. The server's settings say what each tier allows:

| Key | Field | Hub | Without a pass |
|---|---|---|---|
| 0 | the number of the tier | 0 | 0 |
| 1 | the largest item in `copy`, in bytes | 25 MiB | 128 KiB |
| 2 | the room for `copy`, in bytes | 100 MiB | 4 MiB |
| 3 | the longest life in `copy`, in seconds | 1 hour | 1 hour |
| 4 | the largest message to *send*, in bytes | 256 KiB | 256 KiB |
| 5 | bytes a second in and out; absent if not bounded | none | 64 KiB |
| 6 | bytes at full speed before that | none | 4 MiB |

- **Opening decides the tier**, each opening anew: a hub gives its one tier to whoever shows the
  entry. Another server gives tier 0 to whoever shows nothing. The pass that gives a higher one is
  not written yet. What lies in the mailbox already stays until its life ends.
- Tier 0 of such a server is off until a setting turns it on. While it is off, the answer to an
  opening is `access/pass`. The [shares](#shares-of-a-source) of a source bound tier 0.
- In *live* the server sees bytes and not what they are: there a tier slows a file, no more.
- The tier is the mailbox's, so a sender meets the tier of the receiver. What a higher tier of this
  server allows is refused with `tier/refused`, and what no tier allows with `request/too_large`.
- The slots `state`, `card` and `notice` are the same in every tier: they hold the group together.
- **A server has few tiers, at most eight**, because the number on a pass tells its holders apart.

### The copy of the group

A place has two tokens, both from the recovery key like `PLACE` itself:

| Token | Who has it | Right |
|---|---|---|
| **put token** | the host, which is the *keeper* | Puts the copy. |
| **move token** | whoever holds the recovery key, the *mover*; the host keeps only its SHA-256 | Puts and removes the notes, and makes the next place. |

- The first *put* of a copy or a note makes the place. It names the SHA-256 of the token that it
  does not carry in the header `CBB-Other`, and needs an entry on a hub. From then on only these two
  tokens are taken. Reading needs the place alone.
- **A place stands in for the entry**, because a new host may not have met the hub. `CBB-Entry` is
  then `PLACE.TOKEN`, a place that this hub keeps and one of its tokens:
  - With the move token of the old place the new host makes the **next place**, for the new recovery
    key. In the same step, once the copy is on the disk, the old place is closed: it gives no right
    any more and takes only `used`. So each place makes one other at most.
  - With the put token of its place the host opens one mailbox and prolongs it. The place gives no
    second one while the first is open.
- A host in a stranger's hands has no move token. It can spoil the copy, but can write no false
  note, close no place, and make none from this one.
- Another server needs no entry, but takes the old place the same way. The client SHOULD name it.

## A mailbox

### Opening and closing

`PUT /cbb/1/box/NAME` has no body. The mailbox is then open for 35 days, and each further opening
starts the 35 days anew. A device opens its mailbox at each start, and once a day while it runs.
The answer is the map of its [tier](#tiers). When the time is over, the mailbox goes with everything
in it. Closing does the same at once and answers `204`.

### Live

`GET /cbb/1/box/NAME/live` answers `200` with a body in chunks that does not end. The body is a row
of frames: a length of 4 bytes, big-endian, then a CBOR map of that length.

| Key 0 | Frame | Other keys | Meaning |
|---|---|---|---|
| 1 | `ready` | 1 the seconds between two pings | The first frame: from now on messages arrive. |
| 2 | `message` | 1 the bytes | One message that a putter sent. |
| 3 | `kept` | none | Something new is kept: list the items. |
| 4 | `ping` | none | The connection lives. |
| 5 | `end` | 1 why: 1 another connection, 2 the mailbox closed, 3 the server stops | The last frame. |

- **One connection for a mailbox.** A new one takes the place of the old, which gets `end`. A phone
  that changed its network is not kept out by its own dead connection.
- **The owner connects first and lists the items after `ready`.** What is put in between makes a
  `kept`, so nothing is missed. The server joins several `kept` that wait into one.
- A ping comes after 30 s without another frame. A client that hears nothing for 75 s connects anew.
- The owner sends nothing after its request: a byte from it ends the connection. Nothing of it stays
  then but the mailbox, and messages that waited in it are gone.

### Send

`POST /cbb/1/box/NAME/live` passes its body on as one `message`. `204` says that the message is on
the owner's connection, and not that the owner has read it. If the owner is not connected, the
message is dropped and the answer is `mailbox/away`. If too much waits for a slow owner, it is
dropped with `mailbox/busy`. The server never keeps a message for later, and does not say who sent
it: the seal around the message does. A receiver MAY take less at once than its tier allows, as a
small device does, and says how much in its contact card.

### Put

`PUT /cbb/1/box/NAME/items/SLOT/TAG` keeps its body as the item of `TAG` in `SLOT`.

- **The tag** is 16 random bytes that stand for one sender in this mailbox. The sender uses the same
  tag for every put. The server takes a tag that it has not seen and learns nothing else about the
  sender.
- **`CBB-Life`** is required: how many seconds the item is kept, from 1 to the longest of its slot,
  in `copy` of the tier.
- **A newer item replaces the older one of the same tag in the same slot**, and nothing else. The
  newer is the one whose request arrived later. A put that arrived earlier and finishes later is
  answered `item/older`.
- **The change is whole.** Until the last byte is there, the owner finds the older item. A put that
  breaks off changes nothing.
- The answer is a map: 0 the ID of the item, 16 random bytes; 1 the number 1 if the owner is
  connected now, else absent. A sender needs no push then.
- For the slots `state`, `card` and `notice` the answer comes when the item is on the disk. Items in
  `copy` do not outlive a restart of the server.

| Slot | Holds | Largest item | Longest life |
|---|---|---|---|
| `copy` | A sealed copy, or the mark of a secret. | of the tier | of the tier |
| `state` | The newest group state, or the closing of the group. | 256 KiB | 35 days |
| `card` | The sender's new contact card. | 64 KiB | 35 days |
| `notice` | A sealed notice, such as that the sender leaves. | 4 KiB | 35 days |

### Get

`GET /cbb/1/box/NAME/items` answers a map: 0 an array of the items, the one put last first, 4,096 at
most; 1 the number 1 if older ones are there, which come once some of these are dropped.

| Key | Field |
|---|---|
| 0 | the slot, as text |
| 1 | the tag |
| 2 | the ID of the item |
| 3 | its size in bytes |
| 4 | how long it lay, in milliseconds |
| 5 | how long it is still kept, in milliseconds |

`GET .../items/SLOT/TAG` answers the bytes, with the ID in `ETag` and the time it lay in `CBB-Lay`,
in milliseconds. After a connection that broke off, the client asks for the rest with
`Range: bytes=N-` and the ID in `If-Range`. If the item changed meanwhile, the whole new one comes.
The server takes no other form of range.

**Taking an item does not delete it**, because a connection can break in the middle. The owner drops
it with `DELETE` and the ID in `If-Match`. If a newer item is there, the answer is `item/changed`,
and the newer one stays. A dropped item answers `204`.

### Time

- **How long an item lay** counts from the arrival of the put's first line to the first line of the
  answer that gives it out. The time of the upload is in it, and the receiver adds the time since by
  its own clock.
- The server counts with a clock that runs on while the machine sleeps. Across a restart it uses the
  system's date. If the date went back, it counts nothing for the stop.
- Beside the header `Date` of HTTP no answer holds a date, and no client compares its clock with the
  server's.
- An item whose life ended is not given out, also before it is deleted. If the life ends during the
  upload, the answer is `item/over`.

## The copy of the group

A place holds the sealed copy of one group, for a new host. `PLACE` and its two
[tokens](#who-may-do-what) are 32 bytes each.

`GET /cbb/1/group/PLACE` answers everything at once, so that a copy is never read without its note:

| Key | Field |
|---|---|
| 0, 1 | the copy and its ID |
| 2 | how long the copy lay, in seconds |
| 3, 4 | the note `began` and its ID |
| 5, 6 | the note `used` and its ID |

- **The copy** is replaced by each *put*. A client MAY give the ID it replaces in `If-Match`. If
  another copy is there, or one whose put arrived later, the answer is `group/changed`.
- **`began`** lies beside the copy. Its put MUST carry `If-None-Match: *` for a place without the
  note, or `If-Match` with the ID of the note it replaces. So of two devices that begin at the same
  moment one gets `group/changed`, and a note that proves false can be replaced. `DELETE` with
  `If-Match` takes it away.
- **`used`** takes the place of the copy and of `began` in one step. Its put has the same condition,
  about an earlier `used`. After that the place takes no copy and no `began`: the answer is
  `group/used`. An old host that repeats a late put cannot hide that the recovery key was used.
- Each answer to a *put* is a map: 0 the new ID. It comes when the bytes are on the disk and not
  before, because the host sends its change to the group only then.
- A place is kept for a year after its last *put* or *get*.

## Limits

| What | Limit |
|---|---|
| Mailbox | 35 days after the last opening |
| One mailbox: the slots beside `copy`, together | 8 MiB |
| Messages that wait for one owner | 2 MiB |
| Note beside the copy of a group | 4 KiB |
| Request line and headers | 8 KiB, all there within 10 s |
| TLS handshake | 10 s |
| Body in each direction | 64 KiB in every 15 s, and all of it within 15 minutes |
| Connection between two requests | 60 s |
| A write that a client does not read | 30 s |

These differ between a hub and another server, and the settings change them:

| What | Hub | Other server |
|---|---|---|
| Copy of a group | 16 MiB | 16 MiB |
| Disk for copies, for the other slots, for groups | 4 GiB, 256 MiB, 256 MiB | 32 GiB, 8 GiB, 8 GiB |
| Mailboxes | 1,024 | 100,000 |
| Places for groups | 16 | 100,000 |
| Live connections | 1,024 | 16,384 |
| Messages that wait, in all | 64 MiB | 512 MiB |

**What is full refuses the new.** The server never drops one owner's mailbox, item, or connection to
make room for another. A refused request leaves nothing behind. The three rooms on the disk
are apart, so copies cannot crowd out a new group state or the copy of a group.

**The number of senders has no limit of its own**, because a group may have 65,535 devices. Instead
a small item counts for more than it is: as 16 KiB at least in `copy`, and as 1 KiB at least in the
other slots; a message that waits, as 256 bytes at least; a place, as 16 KiB beside its copy. A
mailbox has room for 6,400 small copies at 100 MiB, and for 8,192 small cards. While a device moves to another mailbox, it has two: 1,024 mailboxes are enough for 500 devices.

In its mailbox a newer item counts in place of the older from the start of the put. On the disk both
count until the change. Without a free file handle the server waits a moment and accepts again.

## Shares of a source

Nobody may take everything. What a request costs is charged to its source, at each level at once,
and refused if one level has no room. The levels are those of [the servers'
budget](relay-budget.md#payers).

| What is charged | Network | Wide network | Provider (IPv6) | All |
|---|---|---|---|---|
| **Lasting**: open mailboxes, bytes on the disk, places, live connections, waiting bytes | 1/64 | 1/16 | 1/4 | the total in the table of the server |
| **Short**: handshakes and connections that wait for a request | 1/8 | 1/2 | 1/2 | 256 |
| **Short**: bodies on their way | 1/8 | 1/2 | 1/2 | 512 |

- **Lasting shares are not for a hub.** There nothing lasting begins without an entry or a put
  token, so its totals are enough. The short shares hold on both. A connection for which none is
  free after an answer is closed.
- One address may take 1/16 of what is short. For what lasts it pays as its network.
- A mailbox is charged to the source that opened it last, an item to the source that put it, a place
  to the source that made it. The charge ends with the thing. After a restart a thing counts in the
  total alone, until it is opened or put anew.
- **Work** has a price too: 4 units for a handshake and for a request that the server writes to the
  disk before it answers, 1 for every other request. An address earns 64 units a second and saves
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
| `request/too_large` | 413 | refused | The body is over the limit for one item, message, copy, or note. |
| `request/slow` | 408 | failed | The headers or the body did not come in time. |
| `request/unknown` | 404 | unavailable | No such path, method, or version. |
| `access/refused` | 403 | refused | The token is not right, or the mailbox is not open. |
| `access/entry` | 403 | refused | A new mailbox or place needs the present entry or a place that gives the right. |
| `access/pass` | 403 | refused | Opening without a pass is off. |
| `tier/refused` | 403 | refused | The mailbox's tier does not allow an item or a message so large, or a life so long. |
| `mailbox/closed` | 404 | refused | The owner is proven, and the mailbox is not open: open it. |
| `mailbox/away` | 409 | failed | The owner is not connected; the message is dropped. |
| `mailbox/busy` | 429 | failed | Too much waits for the owner; the message is dropped. |
| `mailbox/full` | 507 | failed | The mailbox has no room for the item. |
| `item/none` | 404 | refused | No such item, or its life ended. |
| `item/older` | 409 | refused | A put that arrived later is there already. |
| `item/changed` | 412 | refused | The item is not the one the request named. |
| `item/over` | 409 | refused | The life ended during the upload. |
| `group/none` | 404 | refused | Nothing is at this place. |
| `group/changed` | 412 | refused | The copy or the note is not the one the request named. |
| `group/used` | 409 | refused | The place is closed: it made the next one, or its recovery key was used. |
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

## The server on a hub

The server is a library, `mailbox/`. The program `cbb-mailbox` runs it with settings of its own, as
on the project's servers. The service of a hub runs it as a second process of the same `cbb`.

**It is a process apart**, with a user of its own where the system has one: strangers reach it, and
the service beside it holds the device's keys and the clipboard. The service starts it again after
an error, later each time.

The two talk over the process's standard input and output, in the frames of [live](#live): a length
of 4 bytes, then a CBOR map. Key 0 says which:

| Key 0 | From | Other keys | Meaning |
|---|---|---|---|
| 1 `start` | service | 1 address and port to listen on, 2 folder, 3 limits, 4 SHA-256 of the entry | The first frame. |
| 2 `entry` | service | 1 SHA-256 of the entry | From now on this one is taken, and no other. |
| 3 `ready` | server | 1 port, 2 `key` | It listens. |
| 4 `taken` | server | none | The new entry holds; the service gives it out only now. |
| 5 `state` | server | 1 mailboxes, 2 bytes on the disk, 3 live connections | Once a minute, for the screens. |
| 6 `failed` | server | 1 an [error](#errors) | It cannot start or go on. |

- The limits are a map: 0 the [tier](#tiers), 1 the room beside `copy`, 2 the disk for copies, 3 for
  the other slots, 4 mailboxes, 5 live connections, 6 waiting bytes, 7 the disk for groups, 8 places,
  and 9 the largest copy of a group.
- When its input ends, the server stops. It never outlives the service.
- The server learns nothing of the group: no member, no removal, no number.
- The hub's core has a mailbox like every other device and reaches it over HTTPS.

## What the server writes down

| Where | What |
|---|---|
| **Disk** | Of a mailbox: its name, the hash of its put token, its tier, the end of its life. Of an item: slot, tag, ID, size, arrival, life, bytes. Of a place: its name, the hashes of its tokens, copy, notes, last use, whether it is closed, the place before it, the mailbox that it opened. Also the server's own key. |
| **Memory only** | The hash of the entry, sources and their shares, live connections, waiting messages. |
| **Log** | Start, stop, and settings. Errors of the server with code, place in the source, and cause. Once an hour: that the disk itself has no room; how often each limit refused, without saying whom; the number of mailboxes and the bytes in use. |
| **Log, debug mode** | Also of each request: the operation, the slot, the size, the status, and how long it took. |

**Never in the log**, in debug mode either: an address of a client, a name of a mailbox, a place, a
tag, an ID, a token, an entry, or any byte of a body. A web server in front of this one MUST keep no
access log for `/cbb/`.

Files are readable by the server's own user alone. The disk by itself opens no mailbox: it has no
secret and no put token. The bytes of a copy are removed when its life ends, and at each start.

## What the server can see

It sees the addresses that connect, which mailbox they belong to and when, and the slot, size, and
time of each item. From these it can work out which mailboxes belong together and which address sent
something. A new host shows it which place follows which. It does not see names, the keys of
devices, who a tag is, or what is in a message, an item, or a copy.

A server that lies can drop, delay or repeat what it carries, and say a wrong time. It cannot change
or make an item. The core deals with repeated and late ones.
