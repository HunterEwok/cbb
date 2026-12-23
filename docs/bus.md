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
| `sealed` | How a store seals the records. |
| `transport` | The trait `Transport`: how messages of the bus travel. |
| `link` | The rules of the connections over the local network, without a socket. |
| `node` | Drives the bus: gives it what came and gives out what it has, turns transfers into whole messages. |
| `message` | The messages of CBB. |
| `clip` | The rule of the current copy, without input or output. |
| `member` | One device: its meetings, its copy, what waits for an answer. |
| `group` | Making and changing the group: the calls the bus cannot do yet are here, and nowhere else. |
| `error` | One error, with the cause under it. |

The core needs an allocator and no operating system. Its feature `std` adds a network and a store
in memory, which the tests use.

- **Records.** The bus gives a record to write, and sends nothing that depends on it before the
  store confirms it. One record is CBB's own, `Copies`: the numbers and the IDs of copies. The
  service and the phones keep them [on a disk](#records-on-a-disk).
- **The device's key** is in the records, or outside behind the trait `Signer`: in a secure element,
  where a signature may wait for a person.
- **Time** is a monotonic clock in milliseconds that the caller passes in. No two clocks are
  compared.
- **Errors** carry the status of the bus, the rule, the section of its specification and the place in
  its source ([errors](reference/errors.md)). `Diagnostics` says whether the log has every step of
  the bus or only errors and refused messages. A line of the log holds no key, no text of a copy and
  no name of a device.

## Records on a disk

`engine/src/cpb/disk.rs` keeps the records of the service and of the phones in the folder `bus`, in
the state folder of the service or the folder of the app.

| File | Holds |
|---|---|
| `KIND-INDEX.record`, `copies.record` | One record each. |
| `index` | The names of the records there are. |
| `key.json` | The key the other files are sealed with. |
| `lock` | Nothing: the program that runs has it locked. |

- **The seal.** Every record and the index are sealed with one random key of the folder
  (`cbb_core::bus::sealed`): the letters `cbb`, the version of the format, a nonce and the
  ChaCha20-Poly1305 box, which binds the name of the record.
- **The key of the folder** is under a key of the system that does not leave the device. An app gives
  32 bytes of its system's key store (`EngineConfig.folder_key`). A computer's service has the
  hardware seal it (`member/src/vault.rs`): on a Mac the Secure Enclave, which `cbb` uses itself
  (`member/src/sekey.rs`), on Linux and Windows the TPM, through `cbb-helper`. Where there is neither,
  where the service may not open the TPM, or with `CBB_TPM=off`, the key lies open in `key.json`, which
  only the service and the system's administrator read; the service's log says why. Hardware that is
  there and fails, or a helper that does not answer, is an error (`records/key`): the key does not go
  into a file. `keys_in` in the [status](core-api.md) says which it is.
- **A write** goes to a new file, which is synced and takes the place of the old one; then the folder
  is synced. Only then the bus hears that the record is kept. After a power cut the folder has the
  old record or the new one.
- **One program** opens the folder. A second one would look to the group like a copied key.
- **A folder that does not open whole** opens not at all, and its files stay as they are. The device
  is in its group still, exchanges nothing, and gives the error for everything about the group; the
  service and the app go on.
- **No copy is written.** The clipboard stays in memory. A copy that did not reach another device
  before this one stopped is lost.
- **Backups.** A device that starts from older records looks to its group like a copied key, and
  stops. So the folder stays out of the iPhone's, the watch's and Android's backups and out of Time
  Machine. The other systems have no mark that all backup programs read: exclude the folder there
  ([upgrades and backups](admin/upgrade-and-backup.md#decide-what-to-back-up)).

| Code | When |
|---|---|
| `records/damaged` | A file is missing, or does not open under the key of the folder. |
| `records/newer` | A later CBB wrote it. |
| `records/key` | The system does not give the key back: another TPM or key store, or one that does not answer now. |
| `records/in_use` | Another program has the folder. |
| `records/files` | The system refuses to read or write a file; `details` has its error. |

## Over the local network

`engine/src/cpb/lan.rs` carries the bus between any two devices: TCP with TLS 1.3, ALPN `cbb/5`, the
certificates made for one connection. The TLS only hides the traffic from who listens; who is in the
group the bus proves. `cbb_core::bus::link` has the rules, `lan.rs` the sockets and the threads.

- **A message** goes with its length before it, 4 bytes, big-endian; at most 256 KiB. A length of 0
  is a sign of life. A connection sends one after 5 seconds without a message, and ends after 15
  seconds without anything from the other end.
- **Who speaks first.** The end that connected sends its announcement at once. The other end says
  nothing of its own until the bus took an announcement of a device of the group from that
  connection; then it answers with its own. A stranger has 10 seconds, 8 messages of at most 32 KiB,
  and no more than 4 connections from one address and 16 in all.
- **Whose a connection is.** An announcement names a device; anybody who heard it can repeat it. The
  first packet that opens under the keys of the session proves the device. Only then is it online.
  Until then a message to it goes over every connection that names it.
- **Before the proof** a connection has 60 seconds, 64 messages and 512 KiB, whatever keeps it busy.
  Of those that others made there are at most 4 of one device, 8 from one address and 64 in all, and
  as many of its own; the next one takes the place of the oldest one from the address that has the
  most. While the host is away nothing is proven, and the devices connect again each minute.
- **One connection** stays between two devices that connected to each other: the one whose
  certificate has the lesser SHA-256. The other one ends after 2 seconds.
- **Connecting.** The caller names places, up to 1,024, each with up to 8 addresses (`host.found`,
  `cbb service -peer`, mDNS). A place where nobody answers is tried again after 1 second, then twice as
  long each time, up to 60.
- **From where.** Only private, link-local and loopback addresses, and `100.64.0.0/10` when
  `CBB_HOME_CGNAT` is `1`. With `CBB_INTERFACES` a connection counts only when it arrives on one of
  those interfaces, from its own network.
- **The port** is 8764, or `CBB_PORT`. When another program has it, the service opens a free one and
  says so in its log and in the `port` of its [status](core-api.md).
- **The end.** A device that is out of the group, or whose group ended, closes its connections and
  its port. The host of a group that ended stays, to tell the others.

## Finding each other

A device finds the others of its group by mDNS (`member/src/nearby.rs`, `member/src/discovery.rs`): a
computer on the networks where it met its group (`member/src/networks.rs`,
[D-63](decisions/0063-mdns-publishing-only-on-group-networks.md)), a phone while its app runs
(`ffi/src/engine/near.rs`). The apps themselves search for nothing.

- **What it announces.** The service `_cbb._tcp`, its port, its private addresses, `v=2`, and as its
  name and its host's name 8 random bytes in hex. The name is new at each start and after each change
  of network, port or address. Nothing of the device, its system or its group is in it.
- **What it takes.** Each place with `v=2` or with no version is one to connect to: whether a device
  of the group is there, the connection shows.
- **Known networks.** A computer without a list takes the networks it is on as known, and
  `cbb network` adds those of the moment. A network is its IPv4 networks (its IPv6 ones when it has
  none) and, on Linux, the link-layer address of its gateway. `networks.json` in the state folder
  keeps at most 64, each as a hash under a random key, and goes with the group.
- **On any other network** a computer is silent: no port, no announcement, no search. An address
  given with `-peer` it still connects to. The reason `new_network` in `cbb status` and in the apps
  says so and names the interfaces.
- **Interfaces.** `CBB_INTERFACES` limits all of it to the interfaces it names.
- **Floods.** With more than 1,024 records mDNS starts again empty, and waits up to a minute before
  it does while the flood lasts.
- **A phone** opens its port and announces itself only while its app is on the screen and its exchange
  is on, also during a background refresh of the iPhone; when the app leaves the screen, both are gone
  before `host.pause` answers. In the background Android's foreground service, Aurora OS and Sailfish OS
  let it search and keep its connections; on iOS and HarmonyOS everything closes.
- **A phone with its exchange off** does nothing on the local network: no search, no connection, no
  announcement, no port, and what is open closes. So it learns that the group changed, or that it was
  removed, only once its exchange is on again.
- **A phone's networks** are those with a private address that are neither a tunnel nor the mobile
  network. It takes no connection that arrived at another address. It keeps no list of known networks.
- **On an iPhone** the system's Bonjour searches and announces (`member/src/discovery/bonjour.rs`):
  iOS gives an app no multicast socket without an entitlement. Refused by the person, the search
  starts again after a second, then after twice as long each time, up to 30.
- **Beside others.** Port 5353 is shared with avahi and the system's own mDNS. On FreeBSD that takes
  a socket that root opened, so `cbb service -user` opens it before it gives up root.

## The switch

`clip.sync` turns the exchange of this device off, for good or for a while (`core/src/bus/switch.rs`).
A computer stays connected and says so in `hello`: it takes no copies and names none of its own, and
the others show it as off. A phone leaves the network ("Finding each other"), so the others show it
as away. A copy that comes all the same is refused with `off`. What is copied there meanwhile stays
there, also after the exchange is on again; the group's copy comes then.

The record `switch` keeps it over a start, with its end by the time of day. Another device cannot
turn it yet.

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
  to 16 of them. A move of the host takes two. One that missed more stops with
  `bus/stopped_update_unavailable`, also after a start, and joins again as a new device. Only the
  host it knows can tell it so. If the group has another host by then, the device goes on waiting for
  the old one (`Host`).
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
| 3 | `hello` | control | 4 version of the app, 5 what the device is, 6 its last copy, 7 number, 8 number of the group settings, 9 what it takes, 10 its system, 11 the version of its system, 12 the address of its network card | `hello` |
| 4 | `copy` | copies | 4 ID of the copy, 5 number, 6 the device it was copied on, 7 age in seconds, 8 its items, 9 the text | `ok` or `refused` |

- **The last copy** in `hello`: 0 its ID, 1 its age in seconds, 2 its state (0 lives, 1 a secret,
  2 over, 3 unsent), 3 the group's copy the device had when it made this one.
- **What a device takes**: 0 copies, 1 secrets, 2 pastes, 3 actions; each 0 or 1.
- **What a device is.** Fields 10 to 12 may be absent. The system is 1 to 16 lowercase letters and
  digits (`linux`, `ios`). Its version is a text of 1 to 32 bytes without control or invisible
  characters. The address is the 6 bytes of the MAC address; only a computer on Linux sends it. A
  `hello` that breaks this is not taken, and the log names the field (`hello/os`,
  `hello/os_version`, `hello/mac`), never what stood in it. The examples in
  `testdata/bus/hello.json` hold for every reader.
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

- images, files and secrets, and texts over 64 KiB, by `get` and `range`;
- group settings and admins;
- commands: paste, actions, mute;
- turning the exchange off from another device, and leaving a group;
- a device's name at joining, and everything allowed on it by default (D-152);
- releases that one device of the group fetches for the others;
- an action that another program of the same user follows or answers;
- the proof that a device's key is in its hardware;
- the way over the internet;
- the sealed copy for a sleeping device, pushes and waking: the phones hand their push token to the
  core already;
- the device's side of the [server with mailboxes](mailbox.md), and the copy of the group on that
  server.

## Tests

`core/tests/bus.rs` runs whole devices on the real bus, with a network and a clock of the test. It
covers loss, order, restarts, a host that is off, and records that fail; 60 random runs mix them. The
group is made beforehand
([testdata/bus](../testdata/bus/README.md)). `engine/tests/disk.rs` starts devices of it from a folder
and cuts the power in the middle of their writes. `engine/tests/lan.rs` connects engines over real
sockets, and `internal/service/lan_test.go` whole services; `core/src/bus/link/tests.rs` plays two
devices that connect to each other in 399 orders.
