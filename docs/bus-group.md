<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# Settings, commands, the server and leaving

For engineers who work on the core: what the devices of a group on the [bus](bus.md) say to each other
beside copies. The form of the requests and their protocols are in
[The exchange on the bus](bus-exchange.md#protocols).

## The settings of the group

How long a copy and a hidden text live, what the host notes of the devices, and where their mailboxes
are (`core/src/bus/settings.rs`).
The person changes them on the host and confirms each change, and the owner key signs it: every group state of
the bus has the SHA-256 of the settings that belong to it (`format.md` of the bus, 5). A device takes no others,
whoever gives them.

| Field | Holds |
|---|---|
| 4 | The number of the settings: the epoch of the group in the upper 32 bits, the count of changes below. The greater one is newer, so those of a new host are newer than all before it. It is not under the signature. |
| 5 | How long a copy lives, in milliseconds: 1 minute to 1 hour, 5 minutes by default. |
| 6 | How long a hidden text lives: 5 seconds to 2 minutes, 1 minute by default. |
| 7 | [The marks of the devices](#the-marks-of-the-devices), one after another. |
| 8 | 16 random bytes, new with each change, so that who sees the hash in a group state cannot try out which settings give it. |
| 9 | The [cards](bus-exchange.md#over-a-server) of the devices that have a mailbox, each with the ID of its device. |
| 10 | 1 when the host takes in what admins bring [without a question](bus-owner.md#the-locks-of-the-admins); absent otherwise. |
| 11 | [The mark of the recovery key](protocol.md#the-recovery-key-on-a-yubikey), 16 bytes, by which every device of the group knows that key. |
| 12 | How many devices the group has. A device makes room for them before it starts the bus. |

- **Giving them out.** The host says in its [state](bus-exchange.md#the-state-of-a-device) which settings it has,
  their number and SHA-256, and says it anew when they change. A device with older ones asks for them
  with `get`, as for any [content](bus-exchange.md#files-and-long-texts), and takes them only with that SHA-256.
  Settings that do not belong to the group state the device is in are not taken, and the device asks the host
  again.
- **A change** is written as the record `next-settings` before the owner key signs, and takes the place of the
  record `settings` once the group state with its hash is in force. After a power cut in between the start compares
  both with the group state.
- **With a device** that is let in, removed or whose rights change, its mark changes in the same group state. The
  first settings of an epoch are the new host's own.
- **The record** `settings` keeps them. Until the host gave any, the defaults hold. The record and what the
  devices ask for have the same bytes, field 0 with the version of the form before them, and the same
  settings always have the same bytes: `Settings::keep` alone writes them, and `Settings::restore` refuses
  everything that it would write another way. A record of an earlier form is not read
  (`records/older`): the group stops, says so, and the person leaves it and makes a new one.
- **The cards** are signed like the rest: the host puts those it heard into the next change that the person
  confirms, the card of a new device into its own admission. Until then a device has them from the devices themselves, which say them when they meet.
- **How many devices.** The settings hold the marks of as many devices as a group of the bus may have,
  65,535. They have 16 MiB at most; the cards take what the marks leave.
- **An admin** has no right of its own on the bus: only the host changes the group. An admin may
  [carry the code of a new device](bus-joining.md#an-admin-carries-the-code) to it, and the apps show who is one. A group has 16 at most (`rights/admins`).

### The marks of the devices

A mark is what the host notes of one device beside what the bus knows (`core/src/bus/mark.rs`), always in as many
bytes. The marks stand in the order of the IDs, and a device of which nothing is noted has none.

| Bytes | Hold |
|---|---|
| 32 | The ID of the device. |
| 1 | 1 for an admin; 2 more for a device that keeps no [copy of the group](bus-owner.md#the-copy-of-the-group), because the person took that off it. |
| 1 | Where it keeps its key: 1 in a file, 2 in its hardware, 0 it did not say. |
| 1 | What it is: 1 a computer, 2 a phone or tablet, 3 a watch, 4 a small device, 0 it did not say. |

- **The last two are the device's own word**, [said at the door](bus-joining.md#the-door) before the person
  decides. The person sees them with the question whether to add the device, then on its page. Nothing
  proves them, so a changed program can say anything ([Threat model](threat-model.md)).
- **The place of the key changes only for the worse.** The state of a device says it too. When it says "in a file" the host
  notes that. When it says "in hardware" of a key that is noted otherwise, the mark stays and the log has a
  line: a key does not move from a file into the hardware.
- **What a state changed** at the host shows there at once. It is signed, and goes to the others, with the next
  change that the person confirms.
- **The kind never changes.** A state that says another one leaves a line in the log.
- **A device that did not say** shows as unknown, never as one with its key in hardware.

## Commands

Any device of the group may tell another one to do something (`core/src/bus/command.rs`). The bus proves
who sent it, so a command has no signature. Remote paste and each quick action go through switches of
the computer, which are on once it joins, and which only its own user turns on again
([Design](design.md#remote-paste)).

A command is the request `do`, which the bus gives once, and its answer says how it ended:

| Field | Holds |
|---|---|
| 0, 1 | The age of the command, and the clock of the sender |
| 3 | What to do: 1 a paste, 2 a quick action, 3 a switch |
| 4 | The text of the paste, up to 120 KiB; the name of the action, up to 64 bytes; or the number of the switch |
| 5 | Of a paste, what to ask for instead of field 4: a text of up to 1 MiB. Of a switch, 1 for on and 0 for off |
| 6 | Of a paste, the ID of an offer whose files are there. Of a switch, for how long in milliseconds: 30 days at most, 0 until somebody turns it back |
| 7, 8, 9 | Of a paste: the text is hidden; it is typed key by key; Enter follows. Each 1 or absent |

| Number | Switch | From another device |
|---|---|---|
| 1 | mute | on and off |
| 2 | the exchange | on and off |
| 3 | remote paste | off |
| 4 | the quick actions | off |
| 5 | the exchange over the internet | off |

For what only the device's own user turns on, the answer is `no_command`.

- **It may wait in a mailbox**, but is begun only while it is at most 10 seconds old. The person who gave it
  waits no longer than that for something to happen. Of an older one the sender hears `late`.
- **The outcome** is the answer: done, or a [word](reference/errors.md#refused-commands) that says why not.
  Without an answer the wait ends after 30 seconds. When the command went nowhere, the device was not
  reached and nothing happened there. When it went out, nobody knows, and the sender says so with the
  word `no_answer`; nothing sends the command again.
- **What the other one lets others do** its state says, and says anew when its user changes it. So an
  app offers a paste or an action only where it can go through, and names the reason `off` elsewhere
  ([The app's state](api.md)). The sender asks all the same: the computer decides, and its refusal
  becomes a notice there that its user can act on. A phone carries out neither.
- **How many.** A device carries out 8 commands of others at once; one more is refused with `busy`. The service
  counts pastes and actions for each device ([limits](reference/limits.md#remote-paste-and-quick-actions)).
- **Images and files to paste** go first, as an offer for this one device. The command follows once they are there and names
  the offer.
- **Nothing prints** the text of a paste.

## The switch

Two things turn off on a device, for good or for a while, by its own person or with `set` from another
device (`core/src/bus/switch.rs`). The record `switch` keeps both over a start: the end by the time of day,
and which other device did it. Who comes last decides, also the device's own person.

- **The exchange** (`clip.sync`). A computer stays connected and says so in its state: it takes no copies
  and names none of its own, and the others show it as off. A phone leaves the network
  ([Finding each other](bus.md#finding-each-other)), so the others show it as away and cannot turn it on.
  A copy that comes all the same is refused with `off`. What is copied there meanwhile stays there,
  also after the exchange is on again.
- **Mute.** A muted device takes the copies of the others and gives none of its own, also none that a
  person sends. What is copied there meanwhile stays there. Its state has the time until the end, 0 for
  no end, so all devices show it.

## The server of the group

Over the internet the devices of a group meet at one [server with mailboxes](mailbox.md). It does two things: it
keeps what comes for a device that sleeps, an hour at most, and it passes on at once what comes for one that is
connected.

- **Which one.** The project's server, `cbb.tools`, unless the person names one of their own. Both run the same
  program. The project's takes texts and commands alone; images and files go over a server whose
  [settings](mailbox-settings.md) put no limit on them.
- **It is a setting of the group**, field 13 of the [settings](#the-settings-of-the-group), signed with the owner
  key like the others. Only the host changes it: the person gives it the server's
  [link](mailbox.md#the-link-of-a-server), and every device follows. The link has the path, so it is as secret as
  the settings are. A record without the field means the project's server.
- **Before the change** the host asks the new server what it takes. One that does not answer, or is no server of
  CBB, is refused with the reason, and nothing changes.
- **There is one, without a spare.** When a server of the person's own does not answer, every device says so. None
  goes to the project's server by itself.
- **Each device's own switch.** Sync over the internet is on from the moment a device joins, which the apps and `cbb`
  say before. On the device that makes a group it is off until its user turns it on and agrees
  that it reaches a server on the internet. Nobody turns it on for another device.

### When the server changes

A device keeps its switch, the server and the seed of its mailboxes in the record `away`
(`core/src/bus/away.rs`). Field 14 of the settings counts the changes of the server.

- **A mailbox of its own at each server.** The secret of a mailbox is HKDF-SHA256 of the seed with that count. So
  the server before knows a secret that opens nothing at the new one, and it cannot tell which mailbox there
  belongs to which of its own.
- **The others know the next mailbox in advance.** The [card](bus-exchange.md#over-a-server) of a device names, beside
  its mailbox, the name and the put token of the one that it will have after the next change, wherever that is. A
  device that takes the new settings finds the others at the new server at once.
- **Who slept through the change** still opens its mailbox at the server before. The others put things into both until
  it says in its state that it moved, and the new settings come to it that way. When the server before is gone, it hears
  of the change once it meets a device of the group on a local network.
- **The mailbox at the server before is closed** by its device, once, as soon as the one at the new server is open. Nobody
  looks into it any more. So who did not hear of the change is refused there at once, and is not told that a
  copy lies there.
- **After two changes in a row** a card says nothing of the third server. Such a device is met again as after a server that is gone.
- **A new host** finds the server in the [copy of the group](bus-owner.md#the-copy-of-the-group). It counts on from
  there, and a device that sees a count it had already makes itself a new seed.

**The mailbox** (`engine/src/cpb/away.rs`) is open while the way is on. A phone whose app is not on the screen has
none open.

**What the system lets through.** On Linux and Windows the installer keeps the service on the local
network. `cbb global`, as root or an administrator, adds to that the addresses of the server
(`member/src/awaynet.rs`), and after a change those of the server before too, as long as a device may still be
there. `cbb global` says when the limit no longer fits, and `cbb global allow` brings it up to date.

The windows of Linux and Windows and `cbb ui` run as the person, so they have `cbb allow` do it
(`member/src/allow_cli.rs`). It says first, as the person, whether anything is missing, and only then the system
asks for the administrator, through polkit or User Account Control:

- **Before** the service tries a server that the system does not let it reach: a joining by an invitation, and a change
  to a server of one's own. Without the administrator nothing changes, and the screen says so.
  For a joining, `cbb allow invitation` also writes at once what comes with the group, so that the person is asked
  once: the consent to Enter after a remote paste, and the polkit rule for every preset of the quick actions. When the
  joining then fails, all of it stays, with the server's addresses. Nobody can use it until this device is in a
  group, since its service takes pastes and actions only from the devices of its group.
- **After** this device came into a group or got it back with the recovery key, and after the person turned
  **Internet** on. Joining also writes the polkit rule of the quick actions again, where it is missing. Without the
  administrator the group stays and the window says what does not work yet. Turning **Internet** off and on asks again.

Nobody is asked where nothing is missing. Most systems show the polkit rule to root alone, so after a joining on
them `cbb allow` cannot tell, and the question comes. Nor is anyone asked to forbid again what an earlier
server needed: that stays allowed until the next `cbb global` of an administrator.

## Removing a device

Only the host removes a device (`Member::remove` in the core): any other one gets `rights/not_root`. The
person confirms it, the keys of the group owner open for this one change, and the owner key signs it. One
change takes out one device or several; on a computer the prompt names up to 8.

1. The bus writes what the owner approved. Until that record is there nothing has changed, and the person gets
   the error. Then it writes [the copy of the group](bus-owner.md#the-copy-of-the-group) with the change and
   the new group state, and only after that it tells anyone.
2. The device goes from the list, the others get a new [local secret](bus.md#the-local-secret), and the
   host closes the connections to the removed device. The bus answers a removed device only when it
   announces itself again, which it does over the next connection, within seconds.
3. The removed device erases the group ([When the group is over](#when-the-group-is-over)).

- **A device that is off** can be removed as well: the host lists every device of the group, also one that
  it has not met since it started (`last_seen_ms` 0).
- **No other device has to be on.** Each one hears of the removal when it meets the host again.
- **A message that is lost.** The host says a removal in two answers, and the device asks in between. The
  bus makes each of the three once in a session, so the core keeps them (`core/src/bus/node/notice.rs`) and
  sends the same one again when that device asks again, for as long as it keeps the answer: up to 16 times
  a minute, and over one connection not within 2 seconds. It keeps the last four answers of each device, 64
  in all. A device that was removed so hears it within a minute, whatever was lost, and over a line that is
  bad for longer as soon as a question and its answer come through.
- **A record that is not written** once the change is signed: the error `group/unfinished` says so once, and the
  host goes on by itself, first a minute later, then after twice the time, up to 10 minutes. So it does
  with a certificate of the new group state that it could not write. A power cut before the first of these records
  leaves the group as it was; after it the start goes on with the change.
- **While an earlier change waits** for its records, or for one of them to be deleted, the host signs no other
  one: the removal is refused with `bus/record`, the device stays in the group, and the person asks again.
  The same holds for a device that is [let in](bus-joining.md#from-the-code-to-the-group).

## A key that is copied

The bus proves it when two devices use one key, and stops dealing with that key for good. The bus says so
once; `core/src/bus/known.rs` keeps it over a restart.

- **The others** show the notice `device_key_copied` until the device is out of the group. `cbb status`
  has the words for it, and the log of the service has the moment. They end their connections to it.
- **The device itself** shows the reason `key_copied` when the bus told it, and else that no other device is
  here.
- **The person** removes the device on the main device and adds it again: it gets a new key.

## Leaving

A device leaves by itself (`Cpb::leave` in the engine).

1. It takes and gives no copy any more and says `leave` to every device it has a path to, and puts it into the
   mailbox of every other one, for an hour. It waits for the answers, 3 seconds at most.
2. It erases its records and the key of their folder ([Records on a disk](bus.md#records-on-a-disk)).
   The key goes first, so what a power cut leaves behind opens for nobody.
3. The service or the app forgets what belongs to the group: known networks, the order of the devices,
   and on a computer remote paste, the quick actions and their logs. Other
   settings stay.

- **The others** give a device that left nothing more, show the notice `device_left`, and do not
  count it as away. It is gone from their lists. The host keeps it in its list with
  `leaving`: only the host can take it out of the group, by [removing it](#removing-a-device). When the device starts anew in the group, it is back.
- **Those who slept longer** than that see it as away: nobody tells them.
- **The host** of a group with other devices does not leave it, because nobody could change the group
  any more: `group/root_leaves` names the others, and the person [closes the group](#closing-the-group).
  Alone in its group it erases it at once. One that cannot close it any more
  [leaves without that](#when-the-key-for-closing-is-gone).
- **Records that do not open** are erased without a word to the others, whatever the device was.
- **When erasing fails** the group stays stopped on the device, the error says why, and the person can try
  again.

## Closing the group

Only the host closes the group (`Member::close` in the core, `group.leave` with `close`), once its
person confirmed it. The recovery key signed the closure [at the creation](bus-owner.md#the-keys-of-the-group-owner), so
nobody is asked for that key.

1. The bus writes the record that the group is closed. Every device that is connected hears it then and
   erases the group ([When the group is over](#when-the-group-is-over)).
2. The host stays in the closed group, also after a start, and tells each other device that comes. The
   group exchanges nothing and changes no more: a change is refused with `group/closed`.
3. The person leaves the closed group on the host with `leave`, which erases it as on any other device.

- **Who knows it.** The bus does not say which devices heard of the closure, so CBB does not either: the
  person decides when the others have all been on. A device that comes after the host left hears of it
  from nobody and keeps the group until somebody leaves it there.
- **A record that is not written:** the error `group/unfinished`. The host writes it again a
  minute later, then after twice the time, up to 10 minutes, and before the next change of the group, which is then
  refused with `group/closed`. A start before that finds the group as it was.
- **A joining that is open** ends with the group: the host says `group/closed` there, and a device that waits for
  the answer hears that it is not let in.
- **Records that do not open:** the group cannot be closed, only left on this device.

## When the key for closing is gone

The hardware of a host can lose the key of the owner's keys for good
([On a phone](bus-owner.md#on-a-phone)). Closing then answers `records/key_lost`, and there is no other
way to close: the host leaves with `group.leave` and `without_closing`, and the group goes on without it.

- **The engine finds it out itself**, in the call that leaves: it asks the hardware for the key, and only
  `records/key_lost` lets the host go. With a key that opens the answer is `group/root_leaves`; a key that
  does not open now, one the person did not confirm and a damaged record answer with their own errors.
- **The person is asked after closing failed**, never before. The question says that the group cannot be
  closed, that the others do not hear of it, and names them: they keep the group, without a main device,
  until it is left on each.
- **The recovery key comes first** in that question: it moves the group to another device. The question
  leaves it out where the notice `recovery_not_saved` says that nobody kept one.
- The others see the host as away, as after a device that was lost.

## When the group is over

A device that was removed, or whose group was closed, erases the group by itself (`Cpb` in the engine).
The host of a closed group stays in it.

1. The bus writes the record that says so and stops. The core reads this record back from the disk and
   says `Over` only then; one that is not there is looked for again a minute later.
2. The engine erases the group as after a leave, the key of its folder first. The write that erases the
   key keeps why the group is over in its place, until the device comes into another group. After a leave and
   here the mailbox at the server is closed too, once: what the others still put there would reach nobody. After a power
   cut the next start goes on: with the erasing, or before that with step 1.
3. `engine.status` of a device in no group has this reason, `removed` or `group_closed`, in `why`; the
   start screens and `cbb status` say it, also after a restart.
