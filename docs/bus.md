<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# On the bus

For engineers who work on the core. The core stands on the
[Ciphered Private Bus](https://github.com/HunterEwok/ciphered-private-bus) (CPB): `cbb-core` (`core/`)
is the second of three levels, and its module `bus` alone calls the bus. The module makes a group and
exchanges texts, commands and files in it. The service and the phones' apps run on it
([app API](api.md), "The engine on the bus"). Four more pages: [the exchange](bus-exchange.md),
[the owner of a group](bus-owner.md), [joining a group](bus-joining.md) and
[settings, commands and leaving](bus-group.md).

## Three levels

| Level | Does |
|---|---|
| 1. The bus | Proves who is in the group and who may send to whom, makes the keys of each session, carries transfers between two devices and takes each packet once. It keeps nothing, and nothing goes again by itself. |
| 2. The core, `cbb-core` | Gives the bus memory, records, time, random bytes and a transport; adds the application protocols of CBB, the order of the copies, the way over a server, and sending again. |
| 3. The service and the apps | Talk to level 2 through the [app API](api.md), never to the bus. |

The bus comes from crates.io in one exact version, with its part of a host and one cipher suite, `0x0003`: ML-DSA-65 for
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
| `recognition` | How devices of one group recognize each other there: keys, marks, proofs. |
| `local` | The secrets for that: what a device keeps, what the host makes and gives out. |
| `node` | Drives the bus: gives it what came and gives out what it has, turns transfers into whole messages. |
| `message` | [The application protocols of CBB](bus-exchange.md#protocols). |
| `clip`, `group_time` | [Which copy is current](bus-exchange.md#which-copy-is-current), and the clock that orders them. |
| `content` | [Files and long texts](bus-exchange.md#files-and-long-texts) on their way. |
| `unit`, `card`, `mail` | [Over a server](bus-exchange.md#over-a-server): the wrapper of a packet, where a mailbox is, and the trait of a connection to one. |
| `limits` | [Times and limits](bus-exchange.md#times-and-limits). |
| `settings`, `command`, `switch`, `away` | [Settings, commands and what is turned off](bus-group.md). |
| `member` | One device: what it knows of the others, its copy, what is on its way. |
| `group`, `owner` | [Making and changing the group](bus-owner.md), and the keys of its owner. The calls CBB cannot do yet are in `group`, and nowhere else. |
| `error` | One error, with the cause under it. |

The core needs an allocator and no operating system. Its feature `std` adds a network and a store in
memory for the tests. At its start a device sets aside the memory the bus works in, for a group of up to
twice as many devices as it knows, 16 at least. The stack comes on top.

| Devices of the group | A device that may be the host | Any other |
|---|---|---|
| 16 | 5.3 MiB | 4.6 MiB |
| 256 | 11 MiB | 9.1 MiB |
| 4,096 | 91 MiB | 58 MiB |
| 65,535 | 2.7 GiB | 0.8 GiB |

Of this, 3.5 MiB in a small group and 5 MiB in others are the places for messages of 128 KiB: 12 or 16 for the
requests a device waits on, 16 or 24 for what comes to it.

- **Records.** The bus gives a record to write, and sends nothing that depends on it before the
  store confirms it. Eight records are CBB's own: `Copies` has the newest stamp and the correction of the clock,
  `Local` [the local secret](#the-local-secret), `Devices`, at the host, who has that secret,
  `Settings` and `Switch` [the settings and what is turned off](bus-group.md), and `Owner`, at the host,
  [the keys of the group owner](bus-owner.md), with `Locks` there and `AdminSecret` at an admin
  [beside them](bus-owner.md#the-locks-of-the-admins).
  The service and the phones keep them [on a disk](#records-on-a-disk).
- **The device's key** is in the records, or outside behind the trait `Signer`: in a secure element,
  where a signature may wait for a person.
- **Time** is a monotonic clock in milliseconds from the caller. No two clocks are compared.
- **Errors** carry the status of the bus, the rule, the section of its specification and the place in
  its source ([errors](reference/errors.md)). `Diagnostics` says whether the log has every step of
  the bus or only errors and refused messages. A line of the log holds no key, no text of a copy and
  no name of a device.

## Records on a disk

`engine/src/cpb/disk.rs` keeps the records of the service and of the phones in the folder `bus`, in
the state folder of the service or the folder of the app.

| File | Holds |
|---|---|
| `KIND-INDEX.record`, `copies.record`, `local.record`, `devices.record`, `known.record`, `settings.record`, `next-settings.record`, `switch.record`, `away.record`, `owner.record`, `locks.record`, `admin-secret.record`, `group-copy.record`, `kept-copy.record` | One record each. |
| `index` | The names of the records there are, and the number of their set. |
| `key.json` | The key the other files are sealed with. |
| `lock` | Nothing: the program that runs has it locked. |

- **The seal.** Every record and the index are sealed with one random key of the folder
  (`cbb_core::bus::sealed`): the letters `cbb`, the version of the format, a nonce and the
  ChaCha20-Poly1305 box, which binds the name of the record.
- **The key of the folder** is under a key of the system that does not leave the device. An app gives
  32 bytes of its system's key store (`EngineConfig.folder_key`). A computer's service has the
  hardware seal it (`member/src/vault.rs`): on a Mac the Secure Enclave, which `cbb` uses itself
  (`member/src/sekey.rs`), on Linux and Windows [the TPM](tpm.md) (`member/src/tpm.rs`). Where there is neither,
  or where the service may not open the TPM, the key lies open in `key.json`, which
  only the service and the system's administrator read; the service's log says why. Hardware that is
  there and fails is an error (`records/key`): the key does not go
  into a file. `keys_in` in the [status](core-api.md) says which it is.
- **A write** goes to a new file, which is synced and takes the place of the old one; then the folder
  is synced. Only then the bus hears that the record is kept. After a power cut the folder has the
  old record or the new one.
- **All records at once** change when the group [moves here](bus-owner.md#moving-the-group). The new
  ones go to a set of files of their own, `SET.NAME.record`; the new index names that set, and only
  then the files of the old one go. The number of the set is sealed with each record.
- **One program** opens the folder. A second one would look to the group like a copied key.
- **A folder that does not open whole** opens not at all, and its files stay as they are. The device
  is in its group still and answers everything about it with the error; the service and the app go on.
- **No copy is kept.** The clipboard stays in memory. A copy that did not reach another device
  before this one stopped is lost. Images and files are too large for memory: their content lies in a
  file that nobody can open after the program ends. Only files that another device sent and that wait for the person
  outlast it, sealed ([Files and long texts](bus-exchange.md#files-and-long-texts)).
- **Backups.** A device that starts from older records looks to its group like
  [a copied key](bus-group.md#a-key-that-is-copied), and nobody exchanges with it. So the folder stays out of the iPhone's, the watch's and Android's backups and out of Time
  Machine. The other systems have no mark that all backup programs read: exclude the folder there
  ([upgrades and backups](admin/upgrade-and-backup.md#decide-what-to-back-up)).

| Code | When |
|---|---|
| `records/damaged` | A file is missing, or does not open under the key of the folder. The device leaves the group and joins it again; the main device takes the group back with its recovery key. |
| `records/newer` | A later CBB wrote it. |
| `records/key` | The system does not give the key back now: its hardware does not answer, fails, or is closed to CBB. |
| `records/key_lost` | The key is gone for good: another TPM or Secure Enclave than the one that sealed it, or a phone's key store without it. The device leaves the group and joins it again. |
| `records/in_use` | Another program has the folder. |
| `records/full` | The disk has no room for a record, or its owner's quota is used up. Free some, then try again. |
| `records/files` | The system refuses to read or write a file for another reason; `details` has its error. |

## Over the local network

`engine/src/cpb/lan.rs` carries the bus between any two devices: TCP with TLS 1.3, ALPN `cbb/5`, the
key exchange X25519MLKEM768 and no other, the certificates made for one connection. The TLS hides the
traffic from who listens; that the other end belongs to the group [the proof](#the-proof) shows, and
which device it is the bus proves. `cbb_core::bus::link` has the rules, `lan.rs` the sockets and the threads.

- **A message** goes with its length before it, 4 bytes, big-endian; at most 256 KiB. A length of 0
  is a sign of life. A connection sends one after 5 seconds without a message, and ends after 15
  seconds without anything from the other end. Beside another connection of the same device it is each
  second, and 7 seconds: so one whose other end is gone keeps nobody waiting.
- **A silent connection** is no way to its device any more after 7 seconds without a byte: the device shows
  as offline, a copy for it goes to its mailbox, and this one dials it anew at once beside the silent
  connection. The first bytes of either bring it back. Over a slow line the bytes of a long message count while they
  come. A device that itself was too busy to look, by a second or more, first takes 2 seconds to read what came.
- **Who speaks first.** The first two messages are [the proof](#the-proof), which also says which end
  announces itself first. The other end says nothing of its own until the bus took an announcement of
  a device of the group from that connection; then it answers with its own. A stranger has
  10 seconds and, after the proof, 16 messages and 512 KiB: a former host does not know the new one that
  brings it all the changes of the owner key at once. Packets do not count: a device that was removed sends
  first what it had for this one. The bus gets 64 of them, and the rest is thrown away. There are no more
  than 4 connections of strangers from one address and 16 in all.
- **Whose a connection is.** An announcement names a device; anybody who heard it can repeat it. The
  first packet that opens under the keys of the session proves the device. Only then is it online.
  Until then a message to it goes over every connection that names it. A connection that names a device for
  the first time beside one that is not proven brings once more what the bus had to say to it.
  An announcement may come before the group state that it is of. The device keeps it, the last one of each
  connection, and gives it to the bus again as soon as it has the next state from the host.
- **Before that packet** a connection has 60 seconds, 64 messages and 512 KiB, whatever keeps it busy.
  Of those that others made there are at most 4 of one device, 8 from one address and 64 in all, and
  as many of its own; the next one takes the place of the oldest one from the address that has the
  most. While the host is away nothing is proven, and the devices connect again each minute.
- **One connection** stays between two devices that connected to each other: the one whose
  certificate has the lesser SHA-256. The other one ends 2 seconds after the bus proved the first and something came
  over it since: a device with a new address may have left it behind dead. Until then a message goes over both,
  first over the one that is to stay, which so gets its proof. The question for the clock goes at once for that,
  also when there is nothing else to say, and contents wait until one is chosen. Beside a
  proven one that is alive, one that nobody proves ends as well: the worse one after 2 seconds, the better one after 10.
- **Connecting.** The caller names places, up to 1,024, each with up to 8 addresses (`host.found`,
  `cbb service -peer`, mDNS). A place where nobody answers is tried again after 1 second, then twice as
  long each time, up to 60. When somebody answers at an address and proves nothing, the next try begins with the address after
  it, and the wait grows only once each had its turn. Places with the same addresses are one, and get one
  connection: a device that started again is there under its old name too until that runs out.
- **From where.** Only private, link-local and loopback addresses, and on a computer `100.64.0.0/10`
  when `CBB_HOME_CGNAT` is `1`. The same addresses count where a device joins and announces itself. With `CBB_INTERFACES` a connection counts only when it arrives on one of
  those interfaces, from its own network.
- **The port** is 8764, or `CBB_PORT`. When another program has it, the service opens a free one and
  says so in its log and in the `port` of its [status](core-api.md).
- **The end.** A device that is out of the group, or whose group ended, closes its connections and
  its port. The host of a group that ended stays, to tell the others.

### Over the app

An Apple Watch may open no socket, so the app carries the connection between an iPhone and its watch over
WatchConnectivity (`engine/src/cpb/lan/wire.rs`). Only the way of the bytes is another one: the TLS, the proof and
the limits are those above, and so is the door of a [joining](bus-joining.md). Without an address, all strangers over the
app count as from one.

- **Who begins.** The app does, with `host.wire.open` at both ends and a name of its own for the connection; one end
  dials. The engine does not make a connection of the app again: the app opens the next one when its link is back. Only a main device whose
  person lets a device in dials to the door.
- **The bytes** come as the event `host_wire`, at most 32 KiB at once, and go in at the other end with
  `host.wire.came`. The next piece comes once the app says `host.wire.took`. A piece that nobody takes for 15 seconds
  ends the connection, and so do 256 KiB that the other engine does not read for 2 seconds.
- **The end.** The event says `over`, and the app tells the other end, which calls `host.wire.close`.

## The local secret

A device names itself on a local network only to an end that proved first that it belongs to the same
group. All devices of the group share a secret for that. It gives no right: who holds it and is not in
the group gets no copy, no name and no key.

| | Who has it | Changes |
|---|---|---|
| **The local secret** | every device of the group | at each removal and each new owner key |
| **A return key** of each device | that device and the host | with the host |
| **The return secret** | the host | with the host |

- **What they are.** 32 bytes each. The host makes the local secret at random. The return secret is
  HKDF-SHA256 of the [recovery key's](bus-owner.md#the-keys-of-the-group-owner) 32 bytes with the info
  `cbb local return secret v1`; the host makes it when it makes that key, whether or not the person keeps the key.
  A return key is HKDF-SHA256 of the return secret with the info `cbb local return v1` followed by the ID of the device.
  The local secret and a return key each give two keys by HKDF-SHA256, with the info
  `cbb local mark v1` and `cbb local proof v1`.
- **The number** of a local secret is the epoch of the group and a count within it. The greater one is
  newer.
- **When it changes.** The host makes the new secret once the new group state is in force, writes it to
  its disk, writes down that nobody has it, and only then gives it out with
  [`local_secret`](bus-exchange.md#protocols), in sessions under the new state. A removed device has no such session.
  A host that starts and cannot show that nobody left meanwhile makes a new one. Admission and
  renaming keep the secret. It does not change by time: who takes it out of a device recognizes the
  group until that device is removed.
- **The one before** is taken for 24 hours more, the longest life of a session. It goes sooner when the
  time of day is 24 hours later than at the change, or more than 10 minutes earlier; a device that
  starts without knowing the time does not use it.
- **A device that slept through a change** is found by its return key. The host tries the keys of the
  devices that did not answer for the present secret, and of those it removed while the secret before is
  taken, and of no others. The device has to announce
  itself for that, so on a phone the app has to be open once.
- **Another host** makes both secrets anew and takes the former local secret until every device of the group has
  come and 24 hours more, at most 35 days (`Times::moved`). A removal meanwhile leaves it in its place, for 24 hours
  at least. The host has that secret from its own records, or
  from the device that gave it [the copy of the group](bus-owner.md#for-a-device-outside-the-group). A device that
  missed a change before the move too knows an older one. For it the new host makes the return secrets of the hosts
  before from the recovery keys that the person gave, and erases them with the former local secret. A device that
  was off while the group moved twice, each time to a host that was not lost, does not find it on the local network:
  it says `not_met` after 3 days, and is added again.

### The proof

After the handshake each end takes 32 bytes from the TLS connection, the exporter of TLS 1.3 with the
label `EXPORTER-cbb-local-v1` and no context, which no other connection has.

```
dial   = HMAC-SHA256(proof key, "cbb dial"   ‖ exporter)
answer = HMAC-SHA256(proof key, "cbb answer" ‖ exporter)
```

1. The end that connected sends 96 bytes: `dial` with the present secret, with the one before, and with
   a return key, its own or, at the host, that of the device it calls. Random bytes stand for one
   that is missing.
2. The other end compares the first two with its own secrets, a device also the third with its return
   key, and answers with 32 bytes: `answer` with the key that fits.
3. A host that found nothing yet tries the return keys of the devices that are not up to date, at most
   1,024 for one connection, the next connection the ones after them. So a stranger's 96 random bytes
   cost it less than the handshake did.
4. If nothing fits, the end that was called stays silent, and the connection ends as a stranger's. The
   time until a right answer tells a device that is not up to date, and nobody else, how many of them
   the host tried before it.

| What fits | Who announces itself first |
|---|---|
| the present secret of both ends | the end that connected |
| the present secret of one end, the one before of the other | the end whose present one it is |
| a return key | the device whose key it is, never the host |
| the one before of both ends | nobody; the connection ends |

The rustls connection without the standard library has no exporter, so `core/src/tls/exporter.rs`
derives it from the secret rustls hands to a key log. A test compares it with rustls's own.

### A device that was removed

For 24 hours after the last removal it can still see that a device of the group is near, by its old
secret or, at the host, by its return key, and hears from the bus that it was removed: at once when it is
connected ([bus-group.md](bus-group.md#removing-a-device)). After that nobody on the local network
answers it. A device that did not meet the host for 3 days says so with the reason `not_met`;
the person turns on the host, or leaves the group on this device. The host does not say it of itself.

A device that heard it, or that its group is closed, erases the group by itself
([bus-group.md](bus-group.md#when-the-group-is-over)).

A device that did not meet the host since a removal has the old secret as its present one. Until it does, the
removed device recognizes it.

## Finding each other

A device finds the others of its group by mDNS (`member/src/nearby.rs`, `member/src/discovery.rs`): a
computer in every network, a phone while its app runs
(`ffi/src/engine/near.rs`). The apps themselves search for nothing.

- **What it announces.** The service `_cbb._tcp`, its port, its private addresses, as its name and its
  host's name 8 random bytes in hex, and in the TXT record `v=3` and the marks, `m`. The name is new at
  each start and after each change of network, port or address. Nothing of the device, its system or
  its group is in it. A device that [joins a group](bus-joining.md) has `j=1` in place of the marks.
- **The marks** are three times 16 bytes, 64 characters of base64url: with the present local secret,
  with the one before and with the device's return key, or random bytes for one that is missing. The
  TXT record gets new ones every 10 minutes, under the same name.

  ```
  mark = the first 16 bytes of HMAC-SHA256(mark key, "cbb mark" ‖ name ‖ port ‖ step)
  ```

  The name has 8 bytes, the port 2 and the step 8, big-endian; the step is the Unix time divided by
  600.
- **What it connects to.** Places with a mark that fits a secret of its own for the step before, this
  one or the next, and at the host those whose third mark fits a return key it waits for. The host
  looks for these at most 250 ms in each step, 10 ms at once, and goes on in the next step
  where it stopped: with 1,024 strange places and the 650 devices such a step is enough for, a
  device is found in the first 10 minutes, the last one of 65,535 after some 17 hours. A place
  without a mark that fits gets no connection; the log counts such places once in 10 minutes.
- **A clock that is off.** Two devices find each other while their clocks differ by less than
  10 minutes. A mark that would fit up to 24 hours away connects to nothing and gives the reason
  `clock_off` while nobody else is near.
- **A place somebody named** (`cbb service -peer`, `host.found`) needs no mark. When the other end does
  not prove that it is of the group, the reason `no_proof` names the place.
- **Known networks** (`member/src/networks.rs`). A computer without a list takes
  the networks it is on as known, and `cbb network` adds those of the moment. A network is its IPv4
  networks (its IPv6 ones when it has none) and, on Linux, the link-layer address of its gateway.
  `networks.json` in the state folder keeps at most 64, each as a hash under a random key, and goes
  with the group.
- **On any other network** a computer looks for the others and connects to them, but opens no port and
  announces nothing. So it meets a phone whose app is on the screen, and a computer that knows the
  network; two computers that do not know it do not meet. While nobody is near, the reason
  `new_network` in `cbb status` and in the apps says so and names the interfaces.
- **Interfaces.** `CBB_INTERFACES` limits all of it to the interfaces it names.
- **Floods.** mDNS starts again empty with more than 4,096 records, with more than 524,288 timers for
  what it heard, or when it is 3 seconds behind, and waits up to a minute before it does while that
  lasts. A group of 256 devices stays below, and a busy computer is no flood. The log says which of
  the three it was, and the device keeps its name, so nobody has to connect to it again.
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
- **Another network,** or a computer that woke ([who says so](mailbox-client.md#another-network)): the device looks at
  once where it is and dials every place it knows, without the wait after an earlier try. Each open connection says
  something at once. One on which nothing comes for 7 seconds ends, instead of 15.
- **Beside others.** Port 5353 is shared with avahi and the system's own mDNS. On FreeBSD that takes
  a socket that root opened, so `cbb service -user` opens it before it gives up root.

## Joining the exchange

A device exchanges only after the host answered in this session. Until then `Member::waiting` says
`Host`; it also names a suspension by the host and the reason of a final stop.

The bus makes each message of a session once: the announcement, the answer to another device's, and
the certificate of the host. If one is lost, the two devices never have common keys. Only its answer it
sends again, when the same announcement comes once more and with each later group state. That is of no help to
a new device, which announces its session to nobody before it is in the group.

So `node` keeps these messages for each device until that device answers under the keys of both
sessions. `member` sends them again when a path to the device comes back. After that it waits
5 seconds, then twice as long each time, up to 60. After 15 tries without an answer something else is wrong:
one of the two missed too many owner keys or was removed. The wait then grows to an hour, until a connection or
a session begins anew or the other device says something. The bus takes each message once, however often it comes.

A session that cannot begin, because its record is not written or the device key does not sign its
announcement, begins anew a minute later, then after twice the time, up to 10 minutes, and at once when
a locked phone is unlocked.

When the device key refuses to sign the answer to another device, the two do not hear each other: the
bus makes no other answer in that session. The session goes on for the devices that do. The device
begins a new one only while the key signs, which the platform says (`Signer::signs`) or, where it says
nothing, a signature shows: at once, then not before a minute has passed, then twice the time, up to an
hour. A phone that is unlocked for some seconds makes up for the answer in them, and one that is locked
again keeps its session.

The bus holds what a record that is not written says, and asks for it again when the core tells it the time. The
core does so a minute later, then after twice the time, up to 10 minutes, and before the next change of the group.

The name of a device comes in a packet of its own, which the bus sends with each session and does not repeat.
A device without the name exchanges all the same, and the lists show it without one until the name comes.

## The end of a group and a new owner key

- **A closed group.** Every device says that the group ended (`Stopped`, `GroupClosed`), also after a
  start, and exchanges nothing more. Every device but the host then erases the group
  ([bus-group.md](bus-group.md#when-the-group-is-over)). The bus on the host goes on only to tell the
  devices that were away.
- **A new owner key** begins an epoch of the group. A device in the new epoch waits for its host,
  which gives it the group state of that epoch. The host brings along a device that slept through up
  to 16 of them. A move of the host takes one, and one that is [made again](bus-owner.md#when-the-new-host-is-lost-too) one more. A device that missed more waits (`Behind`): it exchanges
  nothing, the person sees the reason `behind`, and the log names the cause. Its host tells it so
  again after each start, for up to 80 missed keys; after more the device hears nothing and waits for
  its host (`Host`). To exchange again it [joins as a new device](bus-joining.md). Only the host it knows can tell
  it. If the group has another host by then, the device goes on waiting for the old one (`Host`).
- **Another host.** A device that is the host no longer goes on as a member.

## Not built

Changing a group: [the calls that CBB cannot do yet](bus-owner.md#not-built).
The rest that CBB has not written yet:

- everything allowed on a new device by default;
- the apps' screens for files that a phone takes: the engine takes them once an app has one
  ([Files on a phone](api.md#files-on-a-phone));
- the proof that a device's key is in its hardware;
- a screen of the phone apps for [a server of your own](admin/server.md): the link goes to the group on a main device
  that is a computer;
- the project's server and its [push service](wake.md) for this version at `cbb.tools`: until they run there, a group
  needs a server of its own, and a phone whose app is closed gets what lies in its mailbox once it wakes up by itself;
- the Android app does not say its push token yet ([`host.push`](api.md#what-the-host-tells));
- the way of an Apple Watch over the internet, when its iPhone is not near.

## Tests

`core/tests/bus.rs` runs whole devices on the real bus, with a network and a clock of the test. It
covers loss, order, restarts, a host that is off, and records that fail; 60 random runs mix them.
`core/tests/content.rs` does it for files, `core/tests/commands.rs` for commands, and
`core/tests/away.rs` for the way over a server. The group is made beforehand
([testdata/bus](../testdata/bus/README.md)). `engine/tests/disk.rs` starts devices of it from a folder
and cuts the power in the middle of their writes. `engine/tests/lan.rs` connects engines over real
sockets, and `internal/service/lan_test.go` whole services; `core/src/bus/link/tests.rs` plays two
devices that connect to each other in 399 orders. `testdata/bus/recognition.json` has keys, marks and
proofs made by another program.
