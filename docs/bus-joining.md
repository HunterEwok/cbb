<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Joining a group

For engineers who work on the core: how a new device comes into a group on the
[Ciphered Private Bus](bus.md). The bus does the whole of the cryptography and says who the other end is
(sections 8 and 9.9 of its message format). CBB brings the two devices together, carries the code
through the person and asks that person. The code is in `core/src/bus/joining.rs` and
`core/src/bus/node/joining.rs`, the connections in `core/src/bus/link.rs`, the process in
`engine/src/cpb/joining.rs`; what an admin does is in `core/src/bus/carried.rs` and `engine/src/cpb/carried.rs`.

## Three ways on one network

One screen shows something, and the person carries it to the other one. Only the host lets a device in.
A device in another network [comes with an invitation](#from-another-network).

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
- **An admin scans or types for the host** in the first way and in the last one
  ([An admin carries the code](#an-admin-carries-the-code)).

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
- **Whoever is there is a guest.** The door limits how much a guest sends, not what: a guest has 10 seconds,
  16 messages and 32 KiB for each, and there are 16 guests at most, 4 from one address. The bus gets every
  message within these limits and discards what it has no use for; a device of the group it knows by what it
  says, at the door too.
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
after another, by the names they are announced under, until the digits fit one. When it has just heard of
a place, it waits a second for the others before the first. Its person hears that they
are wrong once they fit none that is there, and not in the first
5 seconds: the network may find their device late. From then on it goes nowhere with them: a device that
comes later has other digits, and would lose those to a try with these. The new device serves one host with digits at a time, and the
next one once that one is gone: the bus takes one try with them, and a host that began one in vain could
try no other device for a minute.

**Two hosts at once.** One of them may use up the digits that the other one was given; then both devices of
that joining say so, and new digits work. The other joining goes on: the hosts go from place to place in the same
order, and a host that hears word 8 stays there for a second, so that the one before it gets to its own
device. Only where the network tells one of them of a new device over a second late may both have to type
new digits.

## From the code to the group

1. The two go through the messages of the bus, which repeats what is lost.
2. The host asks its person about the device by the name it gave itself, and shows what the device says it is
   and where its key is. What a list must not show is taken out of the name, and it has 64 bytes at most.
3. The person confirms, and the owner key signs [the change](bus-owner.md). Every device may exchange with
   every other one. On **No** the host drops the request and says so to the device.
4. The new device gets the group state and the local secret. Once it has both on its disk it is in, and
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

## An admin carries the code

The host may be in another room while a new computer stands beside an admin. The person types the digits of the
new device on the admin, or gives it the line of its QR code, and the admin gives them to the host. `cbb pair` does that on
the admin and asks the question on the host; the apps [have no screens for it](#not-built). From
there on the joining is as any other: the host connects to the new device itself, its person decides, and
the owner key signs there. So the two need a path to each other: one local network.

1. The admin asks its own person to confirm, as the main device does before a change. Then it gives the host
   the request [`code`](bus-exchange.md#protocols), once, with a random number for the code. It never goes to a mailbox.
2. The host checks in its own settings that the sender is an admin, reads the code and begins the joining. It answers
   that it was done, or why not:

   | Error | Means |
   |---|---|
   | not allowed, of the bus | It has no admin with this ID, or is no host. Also when the rights went while the code was on its way. |
   | busy, of the bus | Somebody adds a device already, the person at the host or an admin. |
   | `0x8040` | It cannot read the code. |
   | `0x8000` | The code was under way for over 10 seconds. |
3. The admin asks with `code_state` how the code stands: at once, after 1, 2, 3, 5 and 10 seconds, then every
   10. The question says the number and changes nothing, so a lost one is asked again. After each change the
   pauses begin anew from 1 second.
4. The host asks its person, with the name of the admin above the question: **Forwarded by ADMIN**. When the
   group owner allowed it, the secret that came with the code [opens the owner key](bus-owner.md#the-locks-of-the-admins)
   instead, and nobody is asked. Nothing else answers in place of the person.

The host answers with one of these:

| Field 0 | Beside it | Means |
|---|---|---|
| 1 | Field 1: 1, once there was a device with other digits | The host looks for the new device. After wrong digits the same admin may bring others. |
| 2 | Field 2: the name the device gave itself | Its person decides. |
| 3 | Field 2: its name; field 3: its ID | It is in. |
| 4 | | The person said no. |
| 5 | Field 4: 1 late, 2 not saved, 3 ended | The code is over. |

- **Late is all the host says when it does not reach the new device**, whatever the reason, and it says so
  only when the five minutes are over. The admin chose the addresses in the code: a reason or an early end
  would tell it which addresses of the host's network answer. An address of the host itself and a loopback one
  are left out; the others have to be [private](bus.md#finding-each-other). For the same reason
  the host says of digits alone that they were wrong, never of a QR code.
- **Only the admin that brought the code** hears how it stands. Every other device, and a number the host does not
  know, gets `0x8041`. In the first 15 seconds that may mean that the question came before the code, and the admin
  asks on. After the host said that it has the code it means that the host started again: the person looks there.
- **One code at a time** for an admin, and one open at the host. Ten minutes after an admin gave a code it is
  over, also when the admin did not ask how it stands.
- **Without its rights** a former admin brings nothing: the process that asks its person for a code ends as soon as the
  new settings are there, and until then the host refuses.
- **The code is in memory alone**, and what comes with it: at the admin until it went out, at the host until the joining
  begins. No
  record, log or error has it.
- **A host that is away** gets the code when it comes, within five minutes. Closing the screen on the admin does
  not call a code back that the host has: opening it shows how it stands.
- **The question at the host waits** five minutes and is a notice there (`asks_to_join`). Leaving the screen is no
  answer.

An admin knows the code, which the bus means for the new device and the host alone. What a broken-into admin
can do with that is in the [threat model](threat-model.md).

## A watch

An Apple Watch has no camera and opens no connection of its own beside its iPhone. When that iPhone is the main device,
its app [carries the connection](bus.md#over-the-app), and from there on the watch joins as every other device does.

1. The watch makes the code of a new device and shows it. Nothing else connects to it, so the line has
   no address and begins with `cbb://watch?`; its bytes are those of a `joiner` with an empty list of addresses.
2. The iPhone gets the line from the watch itself over their own link, compares it with what the
   person scanned or typed, and gives it to its engine with `carries`: the app opens the connection as soon as
   the process asks for one, and again whenever one ends, until the process is over.
3. The line names the key of the watch. When the host's question is about a device with this very key, it
   has `agreed`: the person said yes by choosing the watch, and the app goes on to the confirmation of the owner
   key at once. Another key gets the ordinary question, whatever the device calls itself
   (`engine/src/cpb/joining.rs`, `LetsIn`).

Only the iPhone that the watch is paired with can carry it, and only the host lets devices in. An admin does not
forward the code of a watch (`join/watch_main`), and a host whose app carries nothing refuses it (`join/watch`).

**To a main device that is another one**, such as a Mac, the watch comes by an [invitation](#from-another-network). The
person makes it there and opens it on the iPhone, and the iPhone's app hands its text to the watch. The watch asks
the person and joins over the group's server, and the main device has its usual question, with the fingerprint. The iPhone does
nothing else for it, and needs no rights.

## From another network

A device in another network joins by an *invitation*, a secret text that the person sends to it. The two meet at a
door on the [server of the group](bus-group.md#the-server-of-the-group): a mailbox like any other, which the host
opens for this invitation alone. The code is in `core/src/bus/node/far.rs` and `engine/src/cpb/away.rs`.

**In a person's words:** the main device makes an invitation, and you send it to the new device as a QR code, a text or a
file. The new device shows its fingerprint. You compare it with the one in the question on the main device, over the phone
if need be, and say yes.

The text is `cbb://join#` and base64url of these bytes. The `#` keeps the rest out of what a browser sends.

| Bytes | Holds |
|---|---|
| 1 | Version, 1 |
| 32, 32 | The secret of the host's code; the SHA-256 of the whole code |
| 32, 32, 32 | The door: the name of the mailbox, its put token and the key of its wrapper |
| 1 | How many packets the server keeps of one thing |
| 4 | Until when it is good, in seconds since 1970 |
| 4 | How often the group had changed its server |
| the rest | The [link of the server](mailbox.md#the-link-of-a-server); nothing for `cbb.tools` |

- **All of it is secret.** Whoever has it may ask to join, once, and may use the server: a link with a secret
  path is in it whole. The apps and `cbb invite` say so to the person when the group has such a server.
  No log, status or bug report has the text, and `cbb` takes it only from a file or standard input,
  never as an argument.
- **Only the host invites**, and any device joins by it. It is good for one hour, with `cbb invite -for`
  up to 24.
- **The host needs its connection to the server**: without it no invitation is made (`away/off`, `away/not_yet`, or
  the error of the server).
- **The new device agrees to the internet** as it joins, and sync over the internet is on there from then on.

What follows is a joining like any other, with these differences:

1. The new device opens a mailbox of its own, puts its first message into the door and names its mailbox beside it.
   The host answers there. The host goes to no other server for a guest: a mailbox elsewhere is
   passed over.
2. **The new device says again what nobody answered**: after 5 seconds, then after twice the pause each time, up to
   one hour, which is as long as the server keeps a message. So a host that sleeps finds one when it wakes up, and a day of
   waiting costs some 33 messages. The pauses begin anew when the new device is connected again.
3. The question of the host has the name and the kind of the device and its **fingerprint**: 30 digits in six groups of
   five, made from the SHA-256 of its key. Both devices show it the same way. The question stays until the person answers
   or the invitation ends.
4. **On No the invitation is over** (`join/invite_refused`): who came has its text, and the device
   that it was meant for needs another one. The same goes for a second device that comes: it hears that another
   one was first (`join/invite_used`).
5. The host puts the [card](bus-exchange.md#over-a-server) of the new device into the settings that the owner key signs for its admission.
   So it reaches the devices that it never met, and they reach it, also while the host is off. A device that joins on the
   local network usually has no card yet: [who finds whom](bus-exchange.md#over-a-server) then depends on the others.

**The door closes** when the new device is in and was met on the way it keeps, after a No, at the end of the time,
when the person cancels, when the group changes its server, and when the host starts again: the code of the
bus is in memory alone. A host that has no connection then closes it once it is back. It remembers 16 such doors, and those
that an invitation names go last. What lies there the server erases after an hour in any case.

- **A new device learns of a closed door from the server** (`join/invite_over`), and from nothing else: a server that does
  not answer is an error of its own, with its reason. When the host started again, the new device hears
  it at its next message, up to an hour later.
- **A phone may sleep** while it waits. What the host said waits in its mailbox for an hour.
- **Guests are bounded.** The door has 16 guests at most. Until the bus knows its device, a guest has 2 minutes, 16 messages and
  32 KiB for each, and all of them together 256 KiB in a minute.
- **The server** sees a mailbox and who puts something into it, as with any other. Nothing says that it is an
  invitation, or whose group it is; a mailbox that lives for an hour can be guessed to be one. At `cbb.tools` the door counts in
  the [share](mailbox.md#shares-of-a-source) of the host's network, and without room there is no invitation.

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
| The disk of the host does not take the request | `join/not_saved`, and nobody is asked. The bus writes the request later, and the host drops it then. The next code has it written at once; while the disk is still full, that code is an error |
| The group is closed | The host ends the joining with `group/closed`, and a device that waits for the answer hears that it is not let in |
| The host has its power cut between the signature and the local secret | The device is in the group and does not know it. The person removes it and adds it again |

A device that asks is no device of the group: no list has it, and nothing is said to it.

## In the programs

- **The app API** opens `add_device` on the host and `join` on the new device
  ([app API](api.md#processes)).
  On an admin `add_device` takes a code and follows it at the host, and `admit_request` is the question about a
  device that an admin brought.
- **`cbb pair`** does both on a computer ([command line](reference/cli.md)). The service keeps a joining while a program
  asks about it, and ends it 30 seconds after the last question (`member/src/service/pairing.rs`); Ctrl+C
  ends it at once. The user's other
  programs [follow it](api.md#one-process-in-several-programs). The window
  on Linux and Windows goes on with the joining that `cbb pair -app` began.
- **The apps** have one screen for both ends ([the apps](apps.md)): the camera first, the code and the digits of the
  device itself with **Show QR Code**, or at once where there is no camera.
- **`cbb invite`** makes an invitation on a computer, and `cbb pair -invite` joins by it. The apps have a screen for each,
  **Send an invitation** and **Join with an invitation**. In the app API they are the processes `invite` and `join` with `invite`.
- **A watch joins through its iPhone** ([A watch](#a-watch)); the screens are in [the apps](apps.md#apple-watch).

## Not built

- The screens for a code that an admin carries on Android, HarmonyOS, Aurora OS and in the window on Linux and
  Windows. They offer **Add a device** on the host alone and pass over the notice `asks_to_join`: on an Android phone that is
  the host nobody can answer the question, and it runs out. The iPhone, iPad and Mac apps have them.
- The other direction: a new device with the only camera scans the code of the host from the screen of an
  admin.

## Tests

- `core/tests/joining.rs`: each way on the real bus, with each message lost once, wrong digits, a refusal,
  a restart, a full disk, and guests who say anything the bus knows and what it does not.
- `core/tests/carried.rs`: the code over an admin, with each message lost once, late or twice.
- `core/src/bus/link/tests/door.rs`: the connections of the door.
- `core/tests/invite.rs`: the invitation over a server in memory: a host and a new device that sleep, a restart, two that
  come at once, everything lost once.
- `engine/tests/invite.rs`: the same over a real server, its shares, and that no log or status has the secret.
- `engine/tests/joining.rs`: whole engines over real sockets.
- `engine/tests/joining/watch.rs`: a watch and an iPhone over a carried connection that breaks at each step, falls
  silent or cuts the messages anywhere, and another watch that comes with the code of the first.
- `core/tests/simulation.rs`: devices that join [in any trouble](testing.md#the-simulation).
