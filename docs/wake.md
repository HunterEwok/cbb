<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Waking a closed phone

For engineers who work on the service `cbb-wake` or on what asks it. This page is the format between the two, and
what the service writes down and sees.

A closed app on a phone hears nothing until the push service of its system wakes it. Only the developer of an app
can ask Apple, Google and Huawei for that, so the project runs `cbb-wake` at `cbb.tools` for every group, with a server of
its own or without. A push names nobody and says only whether the person sees a notification (a **loud** push) or
the app alone wakes (a **silent** one). The app then connects to its group and takes what waits.

The service asks the platform once for each request. It repeats nothing: whoever asked hears what became of it.

## Requests

Both are `POST` over HTTPS to `cbb.tools`, with a body of [deterministic CBOR](protocol.md#conventions) of at most 1,024
bytes. The server's certificate is checked against the public CAs. Every key of a map below is there, and no other.

### A phone asks for its address

`POST /cbb/wake/1/address`

| Key | Field | Meaning |
|---|---|---|
| 1 | platform | 1 Apple, 2 Apple for the builds of developers, 3 Google (Firebase Cloud Messaging), 4 UnifiedPush, 5 Huawei (Push Kit, for HarmonyOS). |
| 2 | token | What the platform gave the app: 1 to 474 bytes. Apple's as its bytes, Google's as its text, UnifiedPush's and Huawei's as the maps below. |
| 3 | voids | 1 when no address that this phone got before may work any more, else 0. |

The answer is 200 with the map `{1: address}`, an address of at most 512 bytes.

The token of UnifiedPush is a map: 1 the endpoint that the distributor gave, 2 the phone's public key (65 bytes) and
3 its secret (16 bytes) of RFC 8291. The endpoint is an `https://` URL with a host name, on port 443.

The token of Huawei is a map: 1 what Push Kit gave the app, 2 the language that the app shows itself in, such as
`zh`. Huawei shows a text as the service sends it, so the service has to know the language.

### A device wakes a phone

`POST /cbb/wake/1/wake`

| Key | Field | Meaning |
|---|---|---|
| 1 | address | The address of the phone. |
| 2 | loud | 1 for a notification, 0 for a silent push. |

The answer is 204 once the platform took the push. That says nothing of the phone: it may be off. The platform keeps the
push for five minutes.

What the phone gets:

| Platform | Loud | Silent |
|---|---|---|
| Apple | An alert with the key of one phrase, which the phone shows in its own language, and a sound. Several show as one. | A background push. Apple delivers it when it likes, and only a few an hour. |
| Google | A data message with `loud` `1`, of high priority | The same with `0` |
| UnifiedPush | One byte, 1, encrypted for the phone (RFC 8291) | The byte 0 |
| Huawei | A notification with one phrase, always the same, in the phone's language. The next one takes its place. | None: `wake/no_way` |

**On HarmonyOS only the person starts a closed app**, with a tap on the notification: Push Kit gives a background message
to an app that runs, and to no other. Whoever asked for a silent push sends the loud one that follows it, as
[always](bus-exchange.md#waking-a-device).

## Errors

An error is a map, with a status of HTTP that fits it. Who asks goes by the code.

| Key | Field | Meaning |
|---|---|---|
| 0 | code | From the table below. |
| 1 | kind | 1 refused, 2 failed, 3 unavailable, 4 bug: the kinds of [the app API](api.md#messages). |
| 2 | message | A short English sentence. |
| 3 | details | The cause, in debug mode only. |
| 4 | wait | After how many seconds it may be asked again. |

| Code | Status | Kind | When |
|---|---|---|---|
| `wake/malformed` | 400 | refused | The request does not have the form of this page. |
| `wake/unknown` | 404 | unavailable | No such path, method or version. |
| `wake/gone` | 410 | refused | The address wakes nobody: the phone has others since, it is too old, the app is gone, or the service never gave it. |
| `wake/often` | 429 | failed | The phone was woken, or this source asked, as often as the settings allow. |
| `wake/no_way` | 404 | unavailable | The service has no way to this phone's platform, or the platform has none for this push. |
| `wake/not_taken` | 503 | failed | The platform did not take the push. |
| `wake/busy` | 503 | failed | All connections are taken. |
| `wake/broken` | 500 | bug | An error that nobody expected, such as a disk that failed. |

The log has the cause of each. Of those that came too often from one source, or found no connection free, it has one
line in 10 minutes, with how many there were past which limit. **Debug mode** follows the build, and `CBB_DEBUG=1`
or `0` in the service's environment overrides it: it adds the cause to the answer, and each of those to the log.

## The address

The service keeps no list of phones. An address is the token itself, sealed with a key that only the service has: a
version (1), a nonce of 12 bytes, and under AES-256-GCM the platform (1 byte), the time it was given (8 bytes,
milliseconds) and the token. Whoever has the address can ask for the phone, and learns neither its token nor its platform.

- An address is over after 270 days.
- When a device is removed from the group, each phone of the group asks for another address with `voids`. The
  service then takes none that it gave this phone before. Until the phone has asked, whoever has the old
  address wakes the phone no oftener than the settings allow.
- A phone whose service lost its key gets a new address as it gets any other, and the old ones answer `wake/gone`.

## Settings

`/etc/cbb-wake.conf`, or the file after `-settings`. `cbb-wake example` prints one with every setting, its default
and what it does: how often a phone is woken and a source may ask, how long an address counts, and where the keys
of the platforms are. The service reads it when it starts, and does not start with a line that it does not take.

It listens on an address of its own computer alone: nginx ends TLS in front of it
([`site/deploy/nginx.conf`](../site/deploy/nginx.conf)) and names the address of who asks in `X-CBB-Source`. How it is
installed: [`site/README.md`](../site/README.md), "The server".

## What the service writes down and sees

| Where | What |
|---|---|
| **Disk** | Its key. Of a phone that asked with `voids`: a hash that only this service can make, and the time since which its addresses count. |
| **Memory only** | How often each phone was woken and each source asked in the last hour, under such hashes. |
| **Log** | Start, and the cause of each error. Never a token, an address of a phone, or the network address of who asked. |

It sees the token of a phone and its platform, from which network address somebody asks to wake it, when, and whether
loud. Of a phone with HarmonyOS it sees the language too. It does not know the group, the devices, who asks, or why. Apple,
Google, Huawei or the distributor of UnifiedPush sees that a push of this app went to the phone, and when.

Huawei's server speaks no TLS 1.3. The service reaches it alone over TLS 1.2, with an ephemeral key exchange and
AES-GCM (`member/src/pushd/tls12.rs`), and goes on to 1.3 once the server takes it.
