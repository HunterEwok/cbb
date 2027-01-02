<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The exchange on the bus

For engineers who work on the core: what the devices of a group on the [bus](bus.md) say to each other
once they have a session, which way it goes, and which copy is current. What the settings and the
commands mean is in [Settings, commands and leaving](bus-group.md).

The bus proves who sent a message, takes each packet once at most, and tells which request an answer is
for. The core adds what the bus leaves to its programs: the order of the copies, the packets of a file
that go again, and the way over a [server](mailbox.md).

## Protocols

Each protocol but one has the form Request and Response of the bus. A device tells the others which ones
it takes in its description, protocol `0x0002` of the bus, where the version of the app is too.

| Protocol | Name | A request may run | Carries |
|---|---|---|---|
| `0xF010` | `tools.cbb.state` | again | 1 `state`, 2 `clock` |
| `0xF011` | `tools.cbb.copy` | once | 1 `copy` |
| `0xF012` | `tools.cbb.content` | no requests | the bytes of a file or of a long text |
| `0xF013` | `tools.cbb.object` | once | 1 `get`, 2 `offer`, 3 `done`, and the notification 4 `took` |
| `0xF014` | `tools.cbb.command` | once | 1 `do`, 2 `code` |
| `0xF015` | `tools.cbb.host` | again | 1 `local_secret`, from the host alone |
| `0xF016` | `tools.cbb.member` | again | 2 `code_state`, 3 `leave` |

- **A body** is one byte, the number in the last column, and a map in the
  [CBOR profile](protocol.md#conventions) with integer keys. An answer is such a map alone, or empty when it says
  only that the request was done.
- **What a reader does not know.** It passes over an unknown field, and refuses an unknown request as not
  supported. A numbered protocol that the other device does not have gets no answer.
- **The sender** is the device the bus names. No message states its own.
- **A request that was not done** gets an error code: those of the bus, and these.

| Code | Means |
|---|---|
| `0x8000` | It came too late. |
| `0x8020` | The device does not have the content. |
| `0x8021`, `0x8022` | The content is longer than the device takes, or there is no room for it. |
| `0x8023` | The exchange is off on the device. |
| `0x8030` | The device has a newer one. |
| `0x8031` | The clock of the sender is ahead of the group's. |
| `0x8040` | The host cannot read the code of a new device. |
| `0x8041` | The host has no such code of this admin. |

- **The reason** of a refusal goes along in debug mode only, for the log. Nobody decides by it.
- **Its own numbers.** The words for a person's command, such as `off`, have codes from `0x8001` on
  ([refused commands](reference/errors.md#refused-commands)).

| Request | Fields |
|---|---|
| `copy` | 0 its ID, 1 its stamp, 2 its age in milliseconds, 3 the text or 4 what to ask for, 5 the clock of the sender, 6 it is hidden, 7 the formatting or 8 what to ask for |
| `get` | 0 the content, 1 how many packets of it are there, 2 the transfer before, which ends |
| `offer` | 0 its ID, 1 what for (1 to save, 3 to paste), 2 the list of the files or 3 what to ask for, 4 its age, 5 the clock |
| `done` | 0 the offer, 1 how it went: 1 saved, 2 damaged, 3 failed, 4 no room |
| `took` | 0 the transfer, 1 every packet up to this one is there, 2 the rows of packets after it that were lost |
| `do` | 0 its age, 1 the clock, 3 1 a paste, 2 a quick action, 3 a switch; the rest is in [Commands](bus-group.md#commands) |
| `code` | 0 its age, 1 the clock, 2 the number of the code, 3 [the code of a new device](bus-joining.md#an-admin-carries-the-code), 4 [what opens the owner key](bus-owner.md#the-locks-of-the-admins) at the host: 32 bytes, when the group owner allowed it |
| `code_state` | 0 the number of the code |
| `local_secret` | 0 the epoch, 1 the count, 2 [the secret](bus.md#the-local-secret), 3 the return key of the receiver |

**What to ask for** is a content: its SHA-256 and its length in bytes.

## The state of a device

Two devices that meet send each other `state`, and the answer is the state of the other one. A device
sends it again when something in it changes. Without an answer it asks after 3 seconds, then after twice
as long each time, up to a minute, and sends once more what the bus says only once
([Joining the exchange](bus.md#joining-the-exchange)). A device whose disk is full asks the
host for the group state again and again; of those answers, each with all of the state, the host sends the last two.

| Field | Holds |
|---|---|
| 0 | What it takes: 0 copies, 1 hidden texts, 2 remote pastes, 3 quick actions, 4 files |
| 1 | The number of the group settings it has |
| 2 | On the host, those settings as a content, for whoever has older ones |
| 3 | While it is [muted](bus-group.md#the-switch), for how many milliseconds more; 0 for no end |
| 5 | [Where its key is](bus-group.md#the-marks-of-the-devices) |
| 6 | What it is: `phone`, `laptop` and so on |
| 7, 8 | Its system (`linux`, `ios`), 1 to 16 lowercase letters and digits, and the version of it, 1 to 32 bytes without invisible characters |
| 9 | The hardware address of its network card; only a computer on Linux says it |
| 10 | Its [card](#over-a-server): where its mailbox is |
| 11 | Which [copy of the group](bus-owner.md#the-copy-of-the-group) it keeps, by the group state; absent when it keeps none |
| 12 | On the host, that copy as a content |
| 13 | The [release](#releases) it has for the others: 0 the number of its `keys.json`, 1 that of its channel file, 2 the signed files as a content, 3 the SHA-256 of each archive that is there |

- **Fields 3, 5 and 7 to 13** may be absent. No device sends a field 4. A state that breaks a rule is not taken, and the log names the
  field (`state/os`, `state/muted`), never what stood in it. The examples in `testdata/bus/state.json`
  hold for every reader.
- **The version of the app** and its protocols come in the description of the bus, once for each session. The
  description also has the kind of the device, as Bluetooth numbers it (a computer `0x0080`, a phone `0x0040`, a
  watch `0x00C0`), its system and the version of it, each when the device knows it. They are for people: no
  device has a right for what it says there.

## The time of the group

The copies stand in the order of one clock: the date of each device and a correction. Nothing else rests
on it, so a second more or less does no harm.

- **`clock`** asks another device for its own clock, for the time of the group as it has it, for the error
  of that, and says whether it ever compared it. An answer that took over 4 seconds says too little.
- **The host's time is the group's.** Where the host is away, devices ask each other, and of two times the one
  with the smaller error holds; of two alike, that of the device with the smaller ID.
- **After a start** a device is not sure of its time until it compared it: its date may have been set.
- **The age of a thing** needs no date. A message has its age and the clock of its sender when it was made. The
  receiver knows what that clock said lately, so it knows how long the message was under way, also in
  a mailbox. What comes from a device whose clock is not known yet waits up to 10 seconds for it.

## How a thing goes

A copy, a command and its outcome, an offer of files or a word that a device leaves goes once.

1. **Straight first.** With a path to the device it goes there, one time.
2. **Then the mailbox.** After 2 seconds without an answer, or at once where there is no path, the same packets
   go to the mailbox of the device, one time, with the time the thing has left. When both arrive, the bus
   drops the second.
3. **Then it is forgotten.** Where the device has no mailbox, or the server does not answer, nobody tries
   again. A copy that was made is made, whoever got it: nobody waits for that, and it is no error. The person hears that the device of a command is away, or that
   a command that went out may have been carried out.
4. **Without a life there** a thing is only passed on, to a device that is connected to its server now: the
   clocks, the states, files, and what the bus itself says.

| Thing | Lies in the mailbox |
|---|---|
| A copy | As long as it lives |
| A command | Until it is 10 seconds old |
| The word of a device that leaves | 1 hour |
| Everything else | Not at all |

Files for one phone and a switch of it are [woken for](#waking-a-device): they wait here until it comes, and go
then, one time.

- **A device without a session** gets nothing: a copy goes to those that have one when it is made. Who begins a
  session later, new or started again, gets nothing of before: what lay in its mailbox does not open.
- **A session that changed** ends what was on its way in it, and nothing goes again in the new one.
- **A group that changed** ends what was on its way too: a device takes nothing that was sealed for the group before.
  The bus seals the same request for the new group, and it goes once the device takes it. One that took it before
  the change only answers.
- **What did not go out yet** waits up to 10 seconds, because the bus has no room for it, the group is changing,
  or the device has not said what it takes. That is no second time. A device takes nothing of the others, apart from
  the host, before the host certified the group state for its session, and sends nothing until then: so what is for
  it waits until its first word in the session and in the group state. One with a mailbox is waited for 2 seconds.
- **A device that wakes up** takes its mailbox first and waits up to 2 seconds for it before it hears the others.
  Otherwise an older copy could come after a newer one, and what the bus says of a new session could end
  the one that the mailbox needs.
- **What only asks** goes again without an answer: the state as [above](#the-state-of-a-device), the clock, the
  description of the bus and the [local secret](bus.md#the-local-secret) after a minute, and the clock after a second
  while something waits for it. It carries nothing that would come twice.
- **The code of a new device** that an admin sends waits up to 5 minutes for the host, as long as the code is good.
- **What is too long** for the mailbox of a sleeping device goes there without its formatting, and if that is
  still too long, not at all: the person gets `clip/over_limit` with both lengths.

## Over a server

A device whose user allows the internet has a mailbox at the [server of the group](bus-group.md#the-server-of-the-group). The others know it by its **card**.

| Field of a card | Holds |
|---|---|
| 0 | Its number: a later one of the same device is greater |
| 1 | The link of the server |
| 2, 3 | The name of the mailbox, and the put token |
| 4 | How many packets a thing may have there, as the server says |
| 5 | The key of the wrapper |
| 6 | The address at which a phone is [woken](#waking-a-device), empty for a device without one |
| 7, 8 | The name and the put token of its mailbox at the [next server](bus-group.md#when-the-server-changes) |
| 9 | How often the group had changed its server |

- **Who has it.** A device says its card in its state. The host puts the cards of all devices into the
  [settings of the group](bus-group.md#the-settings-of-the-group), which the owner key signs with the next change. Of
  two devices that never met one has to know the card of the other: it announces itself there with its own card beside,
  and they need no host for it. So a device finds all whose cards
  the settings had. If both got their cards after the last change, they find each other after the next one. The host does
  not pass cards on unsigned. A device that was away during an admission does not know the new device, whatever the
  cards say, until it hears the group's new state from the host. A device keeps the cards that others said to it in its record `known`,
  sealed, so two that met once find each other over their servers after a start too.
- **A unit** holds one packet of the bus as it is, under a wrapper: 1 byte for the version, 32 random bytes, and a
  ChaCha20-Poly1305 box whose key and nonce are HKDF-SHA256 of the card's key with those bytes as the
  salt and the info `cbb mailbox unit`. Inside stand the ID of the sender, the kind of the unit, and the
  records with zeros after them, 1,280 bytes in all.
- **The wrapper proves nothing.** It hides from the server which device sent a unit, its session, the number of the
  packet and how long it is. Every device of the group has the key, and one that was removed keeps it. Who sent a message, and that nobody changed it, the bus proves.
- **Short messages** for one device that leave together share a unit. One that is longer than a unit, such as an
  announcement, goes in up to 132 shares in one request. The receiver gives the bus nothing of it before it has all
  of them, holds up to 8 that are not whole, and drops one after 30 seconds without a new share.
- **Empty units** hide how long a text is: what is kept in a mailbox goes in 1, 2, 4 and so on up to 64
  units. What is only passed on has none.
- **Two devices that only a server connects** find each other by their announcements, which each passes to
  the others' mailboxes every 2 minutes, and at once when the straight way between them ends. They keep
  nothing there, so a device that sleeps misses them.
- **With the internet off** a device uses no server: it says for 2 seconds, over its server too, that it has no card
  any more, and after that nothing of it goes to a server, no push either. The others see it on the local network only.
  They forget its card, also one that the settings name, as its server may count it as connected a moment longer. A
  device that [moves to another server](bus-group.md#when-the-server-changes) says its last card until its mailbox
  there is open.
- **A new host** that nobody knows yet, on a phone that was never in the group, does the same with
  the cards of the group's copy, and its own card beside. A device answers an announcement from a device
  it has no session with by its own, at most once a minute to each, for the last 8 of them.
- **Files** go over a server only where it takes the most packets, 128. Otherwise the error is
  `clip/no_files`: both devices need the same network, or a server of the person's own.

## Waking a device

A phone whose app is closed has no connection, and only its system can start the app, for a push message. The device
that needs the phone asks the [push service](wake.md) for it, with the address in the phone's card. The message says
nothing of what it is for. `core/src/bus/waking.rs` decides which one goes and when.

| The phone is needed for | Push |
|---|---|
| A copy for everybody | None: the phone takes it when it wakes up, while the copy lives |
| A paste, a quick action | None: they are for a computer that somebody looks at, and a phone carries out no quick action |
| Files or pictures for this phone, a switch of it | One loud, at once |
| The host, for a code that an admin carries, when its person has to confirm it | One loud, at once |
| The host, for such a code that it takes alone | One silent, and one loud 30 seconds later |
| The host, for a session: a device that the host has not let in exchanges nothing | One silent, and one loud 30 seconds later, only while a person acts at the device that waits |

1. **Straight first.** A phone with a path gets no push.
2. **Then its server says** after 2 seconds whether the phone is connected there. To hear it, the device passes on its
   own announcement, which the phone may get twice. A phone that is connected gets no push.
3. **Then the push.** Each goes once, whatever the service or the phone does with it. Before the loud one that
   follows a silent one the server is asked again.
4. **The thing waits** at the device that sends it, 5 minutes at most, and goes as soon as the phone is there: it has
   a path, or was heard over its server. What is heard before any push may be the last word of an app that was closed
   a moment ago, so its server is asked first. The time of the thing itself begins when it goes. After the 5 minutes the person hears that the
   phone is away.

- **A person acts** at a device while its app is on the screen, and for 60 seconds after they copied something there or
  told the app, or `cbb` in a terminal, to do something. What the system or the app does by itself does not count: a
  start, another network, a timer. So a server in a cupboard whose session ends at night never makes the host ring.
- **A device that is not connected to its own server** does not know whether the phone is, and sends nothing until it is.
- **When the service does not do it**, the log says why, and in debug mode the person reads it under the error of what
  did not reach the phone.
- **The address** comes from the service, which seals in it what the system of the phone gave the app
  ([The service that wakes phones](wake.md)). The phone keeps it in its record `away` and asks for another one after 30 days,
  and when the token of its system or the group changed: a device that left had the old one, so that goes.
  The app names the token at each start ([`host.push`](api.md#what-the-host-tells), `engine/src/cpb/reach.rs`). When the service
  does not give an address, the phone asks again later: after a minute, then twice as long, up to an hour, or after
  the time that the service names.
- **A phone with HarmonyOS** takes no silent push, since its system starts a closed app only when the person taps a
  notification: the silent one is refused with `wake/no_way`, and the loud one follows by the same rule.
- **Without an address**, or with the way over the internet off, a phone is away like any other device.

## Which copy is current

The copy with the greatest **stamp** is on every clipboard, in whatever order the copies come. The stamp is
the time of the group when the copy was made, and at least one more than that of any copy the device
knew then. Of two alike, the greater ID wins.

- **A device refuses** a copy older than the one it has, one whose time is over, and one whose stamp is over 2 minutes
  ahead of the group's time.
- **A copy lives** 5 minutes and a hidden text 1 minute, or as long as the [settings](bus-group.md#the-settings-of-the-group)
  say, counted by each device from the age in the message.
- **Two copies made at once** on two devices, within some tens of milliseconds, may stand in the other order: no
  clock is better than that.
- **A copy that nobody took** stays on this device. It is one too when all other devices have the exchange off.
- **The log names a copy** by the start of its number and says which device did not answer in time, which one
  answered later and so has it, that a newer copy took its place before its turn, and that no device said in
  time that it has the copy and no mailbox has it.
- **Only text goes to all.** Images and files that somebody copies stay on that device until the person sends
  them to another one.

**A hidden text** is one that the person or its program marks as private, such as a password. It goes the
same way as any other, with these differences:

- No screen shows it, no log has it, and it has no formatting.
- It leaves the clipboard with its time.
- A device keeps the keyed hashes of the last 64 hidden texts. When one of them is copied again, it is
  hidden again.
- A device that takes none gets the copy without its text, and shows that there is one.

## Files and long texts

A text, its formatting and a list of files go inside the message together up to 120 KiB. What is longer is
named by its SHA-256, and the receiver asks for it.

1. **`get`** names the content and how many packets of it are there. The answer has the bytes themselves up to
   7 KiB, or the number of the transfer on `0xF012` that brings them: packet n has the bytes from
   (packets that were there + n - 1) × 1,024.
2. **As many packets are on their way** as came in the last 2 seconds, from 32 to 512, so that a slow line stays
   free for what is short. The bus gives each packet as it comes, once, in any order.
   The receiver puts them in order, and after every 64, or half a second, it says with `took` up to where it has
   them and which ones are missing.
3. **Only the missing ones** go again, for the bus keeps nothing that it sent. Over a straight connection those are
   the ones that went before it was there: it loses nothing, however long a slow line takes. The sender holds back the packet it
   marks as the last until all others are there: after it the bus takes nothing more in that transfer.
4. **The whole** is checked by its SHA-256 before anybody gets it.

- **When a transfer ends** early, because the group changed or a device began a new session, the next `get`
  goes on where the last one stopped. A device that started anew begins from the first packet.
- **Without a packet for 5 seconds** the receiver asks again, for 30 seconds: a network that was cut
  looks like this until the connection ends. A device whose path is gone is waited for as long. Then the error is
  `clip/away`.
- **How many.** A fetch has 8 contents on their way at once, and a device gives 24 at once. One that asks for more hears
  that it is busy, and asks again.
- **Files for one device.** `offer` has their list: for each its type, path, length, SHA-256, and whether it is a
  folder, up to 10,000 of them. The device answers whether it takes them, asks for each, saves them, and says so with
  `done`. An offer of which nobody asked anything for a minute after it went ends.
- **Names** follow [Names of devices and files](protocol.md#names-of-devices-and-files): the sender cleans them, and a
  list that breaks a rule is refused.
- **The limit** is that of the device that takes, 100 MiB or `cbb config max-copy`, and 1 GiB for one file.
- **On the disk** (`engine/src/cpb/content.rs`) what is on its way is one file, `NAME.content` in the folder of the
  records, sealed in pieces of 64 KiB under a random key that is only in memory. A start removes what a
  power cut left. Files that wait for the person move from there, so they need their room once.
- **Files that wait for the person** (`engine/src/cpb/received.rs`) stay sealed until the person has them, also over a
  restart and when the device leaves the group. A folder for each lot has the sealed content and the sealed `about`: who sent them, when, their names and
  the key of the content. `key.json` beside the folders has the key of all `about`, wrapped as the
  [key of the records](bus.md#records-on-a-disk) is. When the hardware does not have that key any more, the lots go,
  the log says so, and the next ones come under a new key.

### How far files are

The app hears it by the event `clip_files_moving`: all files that are on their way, each with its ID, the other
device, and how many bytes of how many are there. The event comes at once when files begin or end, and at most twice
a second between that. `clip.files` has the same list for an app that began later. Files that are all there and saved
are not in the list any more: the answer of `clip.send_media`, or `clip_files_arrived`, says how it went. Both
devices count the same bytes, those that the receiver has (`engine/src/cpb/progress.rs`):

- **The receiver** counts what it wrote. **The sender** counts what the receiver said with `took`, never more than
  went and never less than before: a receiver that claims too much moves nothing. What came inside an answer, and the
  last packet, count as they go, because nobody confirms them.
- **The same content** in several files goes once and counts once.
- **The last byte** is missing in the list until the receiver says with `done` that it saved all files.
- **A break** changes nothing: the number waits where it was, and goes on from there.
- **On a computer** the service tells of files that go to another device only to the programs of the user who sends
  them, and of files that come to every program that sees `clip.files`. A paste of what was copied here is told to
  nobody, because the service does not know whose it is.

## Releases

One device that got a [signed release](protocol.md#16-signed-releases) from a server has it for the others, so the
group downloads it once.

- **Which one is there** stands in the state, field 13, with at most 16 archives. Only a computer or a small device
  that runs the service says it.
- **The signed files** go to every service that has older ones: it asks the device with the newest for them with
  `get`, at most 3 MiB. They are its own once their signatures, dates and numbers hold, as if they came from a
  server, and then it has them for the others too. What does not hold is not asked for again from that device.
- **An archive** goes only to a device that wants to install it. It asks one device that has it after the other. The
  length and the SHA-256 have to be those of the signed files.
- **The way** is that of files: straight, or over a server without a limit. A release never lies in a mailbox.
- **Nobody is trusted for it.** The device that gives a release may be any of the group: what counts are the signatures.

## Times and limits

`core/src/bus/limits.rs` has them all, because the devices of a group have to agree. What a mailbox takes is a
[setting of its server](mailbox-settings.md) instead.

| What | How much |
|---|---|
| A thing waits for the answer before it goes to the mailbox | 2 s, and 1 s more for each 64 KiB |
| A thing that the bus does not take yet waits | 10 s |
| A command is begun only when it is at most this old | 10 s |
| The outcome of a command is waited for | 30 s, anew each time more of its content came |
| Commands of others that a device carries out at once | 8 |
| A device that leaves waits for the others | 3 s |
| A device whose person turned the internet off says so over its server | 2 s |
| The clock of another device is read again after | 1 h |
| A thing waits for a phone that is woken | 5 min |
| The loud push follows the silent one after | 30 s |
| A person acts at a device after they did something there | 60 s |
| A phone asks for another push address after | 30 days |
| A phone that got no push address asks again after | 1 min, then twice as long, up to 1 h |
| The longest message, text or paste | 128 packets, 1 MiB |
| A transfer without packets is dropped, once such ones take half of the places, or three quarters while the mailbox was not taken yet | 2 min |
| A request that the bus does not take now goes again | after 250 ms, then twice as long, up to 8 s |
