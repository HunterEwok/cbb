<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# On the bus

For engineers who work on the core. The core stands on the
[Ciphered Private Bus](https://github.com/HunterEwok/ciphered-private-bus) (CPB): `cbb-core` (`core/`)
is the second of three levels, and its module `bus` alone calls the bus. The module holds a
group that exists already and exchanges texts in it. The service and the phones' apps run on it
([app API](api.md), "The engine on the bus").

## Three levels

| Level | Does |
|---|---|
| 1. The bus | Proves who is in the group and who may send to whom, makes the keys of each session, carries transfers between two devices. It keeps nothing, repeats nothing and confirms nothing. |
| 2. The core, `cbb-core` | Gives the bus memory, records, time, random bytes and a transport; adds messages, the rule of the current copy, and sending again. |
| 3. The service and the apps | Talk to level 2 through the [app API](api.md), never to the bus. |

The bus comes from its repository at one commit, with one cipher suite, `0x0003`: ML-DSA-65 for
devices, ML-DSA-87 for the owner of the group, X-Wing, ChaCha20-Poly1305 and SHA-256. CBB calls its
Rust interface; no C is built.

## Parts of `cbb_core::bus`

| Module | Holds |
|---|---|
| `memory` | The tables and bytes the bus works in, sized for the devices of the group. |
| `records` | The trait `Records`: what a device keeps between starts. |
| `transport` | The trait `Transport`: how messages of the bus travel. |
| `node` | Drives the bus: gives it what came and gives out what it has, turns transfers into whole messages. |
| `message` | The messages of CBB. |
| `clip` | The rule of the current copy, without input or output. |
| `member` | One device: its meetings, its copy, what waits for an answer. |
| `group` | Making and changing the group: the calls the bus cannot do yet are here, and nowhere else. |
| `error` | One error, with the cause under it. |

The core needs an allocator and no operating system. Its feature `std` adds a network and a store
in memory, which the tests use.

- **Records.** The bus gives a record to write, and sends nothing that depends on it before the
  store confirms it. A `secret` record holds a private key or a random seed: the store seals it with
  a key of the system. No record goes into a backup: a device started from an older copy looks like a
  copied key, and stops. One record is CBB's own, `Copies`: the numbers and the IDs of copies.
- **The device's key** is in the records, or outside behind the trait `Signer`: in a secure element,
  where a signature may wait for a person.
- **Time** is a monotonic clock in milliseconds that the caller passes in. No two clocks are
  compared.
- **Errors** carry the status of the bus, the rule, the section of its specification and the place in
  its source ([errors](reference/errors.md)). `Diagnostics` says whether the log has every step of
  the bus or only errors and refused messages. A line of the log holds no key, no text of a copy and
  no name of a device.

## Joining the exchange

A device exchanges only after the host answered in this session. Until then `Member::waiting` says
`Host`; it also names a suspension by the host and the reason of a final stop.

The bus makes each message of a session once: the announcement, the answer to another device's, and
the certificate of the host. If one is lost, the two devices never have common keys.

So `node` keeps these messages for each device until that device answers under the keys of both
sessions. `member` sends them again when a path to the device comes back. After that it waits
5 seconds, then twice as long each time, up to 60. The bus takes each message once, however often it
comes.

## The end of a group and a new owner key

- **A closed group.** Every device says that the group ended (`Stopped`, `GroupClosed`), also after a
  start, and exchanges nothing more. The bus on the host goes on only to tell the devices that were
  away.
- **A new owner key** begins an epoch of the group. A device in the new epoch waits for its host,
  which gives it the group state of that epoch. The host brings along a device that slept through up
  to 16 of them; one that missed more joins again. A move of the host takes two.
- **Another host.** A device that is the host no longer goes on as a member.

## Messages

One transfer carries one message: a map in the [CBOR profile](protocol.md#conventions) with integer keys. A packet
of a transfer holds 1,024 bytes; a device takes 256 packets of the protocol `0xF000` (control) and
128 of `0xF001` (copies), and the bus refuses the rest before it arrives.

| Key | Field | Meaning |
|---|---|---|
| 0 | version | 1 |
| 1 | kind | below |
| 2 | ID | 16 random bytes, new for each message |
| 3 | answers | The ID of the message this one answers; absent otherwise. |

| Kind | Name | Protocol | Fields | Answer |
|---|---|---|---|---|
| 1 | `ok` | the request's | none | none |
| 2 | `refused` | the request's | 4 the reason in a word | none |
| 3 | `hello` | control | 4 version of the app, 5 what the device is, 6 its last copy, 7 number, 8 number of the group settings, 9 what it takes | `hello` |
| 4 | `copy` | copies | 4 ID of the copy, 5 number, 6 the device it was copied on, 7 age in seconds, 8 its items, 9 the text | `ok` or `refused` |

- **The last copy** in `hello`: 0 its ID, 1 its age in seconds, 2 its state (0 lives, 1 a secret,
  2 over, 3 unsent), 3 the group's copy the device had when it made this one.
- **What a device takes**: 0 copies, 1 secrets, 2 pastes, 3 actions; each 0 or 1.
- **An item** of a copy: 0 its type, 2 its size, 3 its SHA-256. A text of up to 64 KiB is in the
  message.
- **The number** of a copy is the sender's own and grows with each one it gives. In `hello` it is
  the number up to which nothing more comes to this receiver, so a copy still on its way is not
  taken for a repeated one.
- A field nobody knows is passed over. A message of an unknown kind or version is answered
  `refused` with `unsupported`, unless it is an answer itself.
- The sender is the device the bus names; no message states it.
- A device remembers the last 1,024 message IDs of each sender and gives a repeated message the
  answer it gave.

## The current copy

What arrives last is on the clipboard. A copy goes at once to every device there is a path to.
Without an answer it goes again after the same times.

A device refuses a copy that is over, one it had before, one with a number this sender used already,
and one older than the copy it has. A copy lives 5 minutes, counted by each device from the age in
the message.

**A meeting.** Two devices that have a path to each other and keys send `hello`, and both come to the
same winner:

1. The copy of one side only, or the same copy on both, stands.
2. An unsent copy, one that reached nobody for 30 seconds, yields to the group's copy. It wins when
   its device had the group's copy before it made this one, or made the group's copy itself: then
   the group copied nothing meanwhile.
3. Of two others the younger wins; of two of one age, the greater ID.

The winner goes to the other side under a new number. A device that got a copy in a meeting meets
the others again, so that the copy comes to all.

After a start a device keeps its numbers and the IDs it saw, not the copy: the group gives it back.

## Not built

**The bus cannot do it yet.** Each call has its final form in `core/src/bus/group.rs` and answers
`bus/not_built` ("CBB cannot do this yet."); the cause names the function of the bus it waits for.
CBB writes nothing in its place. When the bus can do it, the call gets its body and its line leaves
this table.

| Call | Waits for |
|---|---|
| `create`: a group, its owner key and its recovery key | `cpb_core_create_group` |
| `join`: a new device shows its code or digits, or takes the host's code | `cpb_core_start_bootstrapping` |
| `make_code`, `take_code`: the host's side of the same | `cpb_core_issue_bootstrapping_code` |
| `admit`, `remove`, `rename`: a change that the group owner signs | `cpb_core_approve_draft` |
| `close`: the group ends for everybody | `cpb_core_sign_group_closure` |
| `move_here`: another host, with the recovery key and the copy of the group | `cpb_core_take_group_copy` |

**CBB has not written it yet.** This waits for nothing outside:

- a transport over the local network, and records on a disk;
- images, files and secrets, and texts over 64 KiB, by `get` and `range`;
- group settings and admins;
- commands: paste, actions, mute;
- turning the exchange off on this device, for good or for a while, and leaving a group;
- a device's name at joining, and everything allowed on it by default (D-152);
- the port and the interfaces of this device, which `CBB_PORT` and `CBB_INTERFACES` set;
- releases that one device of the group fetches for the others;
- an action that another program of the same user follows or answers;
- the seal of a TPM or a Secure Enclave over the records on the disk;
- the proof that a device's key is in its hardware;
- the way over the internet;
- the apps' words for the reason `host_silent` (the host did not answer yet);
- the sealed copy for a sleeping device, pushes and waking: the phones hand their push token to the
  core already;
- the server with mailboxes.

## Tests

`core/tests/bus.rs` runs whole devices on the real bus, with a network and a clock of the test. It
covers loss, order, restarts, a host that is off, and records that fail; 60 random runs mix them. The
group is made beforehand
([testdata/bus](../testdata/bus/README.md)).
