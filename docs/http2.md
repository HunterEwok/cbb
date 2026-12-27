<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# HTTP/2 in the core

For engineers who work on the core. `core/src/http2` speaks HTTP/2 (RFC 9113) as a client and as a server,
without I/O and without the standard library. A device and a [server with mailboxes](mailbox.md) speak it with each
other: the client in `engine/src/mailbox/wire.rs` and the server in `mailbox/src/line.rs`.

| Part | Does |
|---|---|
| `connection.rs` | `Connection`: the streams, windows and limits of one connection. |
| `head.rs` | What a request and a response say, and which ones are refused. |
| `hpack.rs`, `huffman.rs` | The compression of the heads (RFC 7541). |
| `frame.rs` | The frames and the error codes. |

## How a caller uses it

1. It feeds what TLS decrypted with `feed`, together with the time, and takes what happened with `event`.
2. It asks with `request` or answers with `respond`, and queues a body with `send`, which says how much it took.
3. It says with `consumed` how much of a body it is done with. Only then may the peer send more. A server that has one
   sender wait holds back the window of that stream alone, with `consumed_of_all` and `consumed_of_one`.
4. It sends what `take_outgoing` gives. An error of `feed` leaves a last frame there that tells the peer why.

The caller also keeps the time: the library has no timeouts, so a caller closes a connection on which nothing happens.

## One connection for everything

- **Turns.** The bodies of all streams go frame by frame in turns, at most 16 KiB each. A frame is
  made when the caller takes it, so a short request that comes later passes a long one. This holds
  only if the caller takes little at a time and only when the line is free: what
  the system's buffer has is on its way.
- **Going again.** `Event::Reset` says `untaken` when the server certainly did not begin to work on a request: it
  said `REFUSED_STREAM`, or a number in `GOAWAY` below the stream's. Any other request may
  have been carried out.
- **The start.** A client's settings and window are those of Chrome (`Limits::CHROME`), and the first
  fields of a request have its order. It sends no `user-agent`.
- **Secrets.** The path and what authorizes a request go out as fields that nobody on the way may put
  into a table. This side keeps no table for what it sends, so the length of a head
  says nothing about an earlier one.

## Pings

A ping and the answer to it have a length of their own, by which anybody knows them. With `fills` the caller has an
unknown frame go after each, of the kind `0x2a` and as long as the caller says. Every peer passes over a frame of an
unknown kind (RFC 9113, section 5.5). A web server in front answers without one, so there the answer keeps its length.

## Limits

| What | Client | Server |
|---|---|---|
| Streams at once | 100, or what the server allows | 64 |
| Bytes of a body that nobody consumed, on a stream and in all | 6 MiB and 15 MiB | 256 KiB and 1 MiB |
| A head, packed and unpacked | 256 KiB | 16 KiB; the server with mailboxes takes 8 KiB |
| Frames of one head | 32 | 32 |
| The peer's table of fields | 64 KiB | 4 KiB |
| A body that waits for the line, on each stream | 256 KiB | 256 KiB |
| Answers and heads that the peer does not read | 256 KiB | 256 KiB |

A frame that costs the peer nothing and this side something counts: a reset, also one that the peer
provokes, a ping, settings, a priority, an empty body, a small window, an unknown frame. A connection may
have 500 of them at once and 20 more each second. The next one ends it with `ENHANCE_YOUR_CALM`.

A server push, HTTP/1.1's own fields, two lengths that differ, and a body of another length than the
head says are refused. Priorities are read and passed over, as RFC 9113 has it.

## Tests

- `core/src/http2/tests.rs` has a test for each rule and each flood; the examples of RFC 7541 are in `hpack.rs`.
- The fuzz targets `hpack` and `http2` ([Differential fuzzing](differential.md)) read any bytes, on both sides.
- [h2spec](https://github.com/summerwind/h2spec) finds two differences, both about priorities that depend on themselves,
  which RFC 9113 does not have any more.
