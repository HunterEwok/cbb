<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Joining a group

For engineers who work on the core: how a new device comes into a group on the
[Ciphered Private Bus](bus.md). The bus does the whole of the cryptography and says who the other end is
(sections 8 and 9.9 of its message format). CBB brings the two devices together, carries the code
through the person and asks that person. The code is in `core/src/bus/joining.rs` and
`core/src/bus/node/joining.rs`, the connections in `core/src/bus/link.rs`, the process in
`engine/src/cpb/joining.rs`.

## Three ways

One screen shows something, and the person carries it to the other one. Only the host lets a device in.

| Way | Who shows | Who connects | What is shown |
|---|---|---|---|
| The host has a camera | The new device | The host | A QR code: the code the new device made, and its addresses |
| Only the new device has one | The host | The new device | A QR code: the secret of the host's code, the SHA-256 of the whole and the addresses of the host |
| Nobody has one | The new device | The host | Eight digits, which the person types on the host |

- **Digits go one way**, from the new device to the host. The host never shows any.
- **The code of the host** has 2,699 bytes, too many for a QR code. The new device asks for the rest over the
  connection by that SHA-256 and gets it with zeros in place of the secret. The secret is never on the
  network.
- **Each code is good for five minutes** and for one device. A person can type the line of a QR code
  instead of scanning it.

The line is `cbb://joiner?` or `cbb://pair?` and base64url of these bytes:

| Bytes | `joiner` | `pair` |
|---|---|---|
| 1 | Version, 1 | Version, 1 |
| then | The length of the code in one byte, the code | The secret, 32; the SHA-256, 32 |
| then, up to 6 times | 4 and an IPv4 address, or 6 and an IPv6 address; the port in 2 bytes, big-endian | The same |

## The door

A connection between two devices of a group needs the [local secret](bus.md#the-local-secret), which a
new device does not have. The two meet at the *door*: the same port under the ALPN protocol `cbb-join/1`.

- **It is open only while a person has a code open**: on the host the screen that adds a device, on the
  new device the screen that joins. With the door closed nobody gets past the TLS.
- **Whoever is there is a guest.** The bus of the host gets from it only the messages of a joining. A guest
  has 10 seconds, 16 messages and 32 KiB for each, and there are 16 guests at most, 4 from one address.
- **When the bus names the device**, its connection is one like any other of the group.

Beside the messages of the bus the two say these words. The first byte is 0, which no message of the bus
begins with. Nothing proves a word, so none of them lets anybody in.

| Second byte | Said by | Means |
|---|---|---|
| 1 | the host | It has the code with this SHA-256 of the new device, which begins to join |
| 2 | the host | It has digits, and the new device begins to join with its own |
| 3 | the new device | It asks for the code of the host with this SHA-256 |
| 4 | the host | That code without its secret |
| 5 | the host | The digits are not those of this device |
| 6 | the host | The person did not let this device in |
| 7 | the new device | Where its key is and what it is, one byte each, as in its [mark](bus-group.md#the-marks-of-the-devices) |
| 8 | the new device | Its digits are of no more use: somebody tried others, or it joins already |

**Finding the device of the digits.** A new device announces `_cbb._tcp` as [the others do](bus.md#finding-each-other),
with `j=1` in place of the marks: that it is new, and nothing else. The host goes to such places one
after another until the digits fit one. The new device serves one host with digits at a time, and the next one
once that one is gone: the bus takes one try with them, and a host that began one in vain could try no
other device for a minute.

## From the code to the group

1. The two go through the messages of the bus, which repeats what is lost.
2. The host asks its person about the device by the name it gave itself, and shows what the device says it is
   and where its key is. What a list must not show is taken out of the name, and it has 64 bytes at most.
3. The person confirms, and the owner key signs [the change](bus-owner.md). Every device may exchange with
   every other one. On **No** the host drops the request and says so to the device.
4. The change waits until another device has [the copy of the group](bus-owner.md#when-a-change-is-in-force) with
   it. The new device stays at the door meanwhile, and both go on by themselves.
5. The new device gets the group state and the local secret. Once it has both on its disk it is in, and
   both screens say so. The host waits for that for two minutes; after them the device is in the group
   without all it needs, and the person removes it and adds it again.

**One device at a time.** Another code on the host ends the joining before it.

**A new device keeps nothing** until it is in. Its key and records are new for each joining. When the
person closes the screen, the power goes or the host refuses it, they are erased, and the next try
begins with another key.

## On a network that is none of the group's

A computer opens no port on [such a network](bus.md#finding-each-other). The
code of the host has no address there, and says so in `strange` with the names of the interfaces. A host
that is on no other network shows no code (`join/strange_network`). Only the person adds a network, with
`cbb network` or the button of the window and the Mac app, and the next code has its address.
Digits and the code of a new device work there without it: the host connects.

## Wrong digits

The bus counts the wrong tries of one window for the digits and closes the window at its limit, 20. It
takes one try with each digits, so after a wrong one the new device shows other digits.

- **Only a person opens a window**, with the screen or with its button **Show new digits**. The count begins
  again with each window, so a window that opened by itself would let a stranger guess on. CBB keeps
  no count of its own.
- **Both screens say that the digits were wrong.** The new device does nothing else by that word, which
  anybody in the network can say.
- **Its QR code is still good** then, for as long as its screen is open.

## When something fails

| What | What happens |
|---|---|
| The connection ends in the middle | Both look for each other again. After two minutes the joining is over (`join/lost`) |
| The host starts again | It drops the request of before: the person whom it asked is gone |
| The time of the code is over | `join/late` on the host. The new device goes on showing its QR code |
| The code of the host is old or used, or the host is gone | The new device cannot tell which. It looks for five minutes, as long as such a code lives, and says `join/no_answer` |
| Another program begins to add a device or to join | The process before it is `closed`, with the reason `replaced`, and lets go of its device |
| The new device is gone when the person says yes | It is in the group and does not know it. The host shows it by the name of the question, and the person removes it |
| The disk of the host does not take the request | `join/not_saved`, and nobody is asked. The next code has the bus write it again and drops it; while the disk is still full, that code is an error, and the session of the host goes on |
| The host has its power cut between the signature and the local secret | The device is in the group and does not know it. The person removes it and adds it again |

A device that asks is no device of the group: no list has it, and nothing is said to it.

## In the programs

- **The app API** opens `add_device` on the host and `join` on the new device
  ([app API](api.md#processes)).
- **`cbb pair`** does both on a computer ([command line](reference/cli.md)). The service keeps a joining while a program
  asks about it, and ends it 30 seconds after the last question (`member/src/service/pairing.rs`). The window
  on Linux and Windows goes on with the joining that `cbb pair -app` began.
- **The apps** have one screen for both ends ([the apps](apps.md)): the camera first, the code and the digits of the
  device itself with **Show QR Code**, or at once where there is no camera.
- **A watch joins through its iPhone**, by a code of its own that is not the bus's ([the watch](apps.md#apple-watch)).

## Not built

- Joining from another network by an invitation.

## Tests

- `core/tests/joining.rs`: each way on the real bus, with each message lost once, wrong digits, a refusal,
  a restart, a full disk, and guests who say other things.
- `core/src/bus/link/tests/door.rs`: the connections of the door.
- `engine/tests/joining.rs`: whole engines over real sockets.
- `core/tests/simulation.rs`: devices that join [in any trouble](testing.md#the-simulation).
