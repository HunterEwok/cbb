# Design

For engineers: how Connect Beyond Borders works and why, as built. The document follows the
[arc42](https://arc42.org/overview) template, so each kind of question has a fixed place:
the goals and constraints first, then the context, the building blocks, how they work at run
time and where they run, then the concepts that cut across them, the decisions, the quality
requirements and the risks. The wire format is in [protocol.md](protocol.md), what comes
next in [roadmap.md](roadmap.md), the decisions in [decisions.md](decisions/README.md), and the
threats with their defences in [threat-model.md](threat-model.md).

**On the bus.** The service and the phones run on the [Ciphered Private Bus](bus.md), which proves
who is in the group and seals what passes between two devices. The parts below
about discovery, member connections, records, pairing, sync over the internet and pushes describe
release 0.6, whose servers run at `cbb.tools`; their paths under `core/`, `member/` and `internal/` name
[its sources](https://github.com/HunterEwok/cbb/tree/v0.6.3). What takes their place and is not
built yet is in [On the bus](bus.md#not-built).

## 1. Introduction and goals

Connect Beyond Borders gives one person's devices one clipboard, without a cloud. This part says
what it must do and what it deliberately does not.

### Quality goals

In order of priority, when two of them conflict:

1. **Security.** Only the group's own devices read a copy. Every connection is mutually
   authenticated TLS 1.3 by keys the group's records name; joining needs the user at both
   devices; a lost device is removed in one step.
2. **Privacy.** No accounts, no telemetry, no server that reads the clipboard. The servers a
   group may use over the internet (a forwarder, a blind relay) learn as little as the
   protocol allows (see "Sync over the internet").
3. **Reliability.** Any device may be off at any time; the others keep syncing, and a device
   that comes back converges on the group's newest copy.
4. **Ease.** A copy arrives on the others within seconds (the bench's rule is 10 s), with
   each system's usual copy and paste; adding a device takes a QR code or a six-digit code.
5. **Portability.** The same protocol from a Raspberry Pi Zero W, a router or an ESP32 to a
   workstation, a phone and a watch.

### Goals

- One clipboard for the user's phones (iPhone and Android), watches and TVs, Macs, Windows
  PCs, Linux and FreeBSD machines, routers and small boards on the local network, and over
  from home through the group's own encrypted tunnel.
- Copy and paste with the normal means of each system, and at most one press on the iPhone.
- Linux with and without a desktop, from a Raspberry Pi Zero W to a workstation, without
  depending on a particular distribution or desktop.
- Encrypted and paired; no cloud, no accounts, no telemetry.

### Non-goals

- Sync through anyone else's servers or services. Over the internet, devices reach the group
  only through its own tunnel (see "Sync over the internet").
- Working around iOS. iOS lets an app read the clipboard only after a user action.
- Sync between Apple devices. Universal Clipboard already does it.
- Clipboard history.

## 2. Constraints

What the design cannot choose:

- **iOS** lets an app read and write the clipboard only in the foreground, and keeps no
  network connection of an app in the background, so the iPhone syncs while its app runs or
  at one gesture. A phone is never a hub (D-134).
- **Android** gives the clipboard in the background only to the input method or an
  accessibility service, so the app uses its accessibility service to send by itself.
- **macOS** lets only an app with the Accessibility permission press keys, and asks the user
  before a program reaches the local network; the service therefore runs as a LaunchDaemon,
  and remote paste goes through the Mac app.
- **Windows** drops keys sent to a window that runs as administrator, and to the secure
  desktop.
- **No third-party servers.** Nothing may depend on a service the project does not run or
  the user cannot run (D-3, D-4).
- **Licence.** The code is AGPL-3.0-only with one author (D-1); copied code keeps its own
  licence under `internal/third_party`, `core/src/third_party` and `member/src/third_party`.
- **Small devices.** The protocol core (`core/`) is `no_std` Rust with no I/O, so that it
  fits an ESP32.
- **Signing.** Apple's code signing needs the project's developer account and Windows'
  a code signing certificate; development and CI never wait for them (ad hoc signing).

## 3. Context and scope

A group is the user's own devices, which talk to each other directly on the local network and through
the group's tunnel over the internet. Outside the group there are only the user, the systems'
clipboards and keyboards, and, when the user chooses them, a forwarder or a blind relay. The
pictures of each arrangement are in [how it works](guide/how-it-works.md).

The system context (C4 level 1): the group is the system; everything around it is outside it.

![The system context: a group of devices, the user, the systems' clipboards, an optional forwarder or relay, and the release mirror](images/context.svg)

### Devices and roles

| Device                  | Component                         | How it takes part                                              |
|-------------------------|-----------------------------------|----------------------------------------------------------------|
| Linux with a desktop    | service + desktop connector       | automatic, through the desktop clipboard                       |
| Linux without a desktop, FreeBSD, routers (OpenWrt, OPNsense) | service, optional tmux and console helpers | its own clipboard: tmux, `cbb copy`/`paste` |
| Mac                     | service + pasteboard agent        | automatic                                                      |
| Windows                 | service + clipboard agent         | automatic                                                      |
| iPhone, iPad            | the app                           | one tap or the Action button                                   |
| Android phone           | the app                           | receives by itself; sends by itself (accessibility service) or with one tap |
| Small Linux device      | `cbb` without its helper | `cbb copy`/`paste`/`watch`; no desktop clipboard               |
| Apple Watch, Wear OS watch | the watch app, through its phone | shows the group and its events, switches sync on its phone  |
| Android TV, set-top box | the Android app                   | as an Android phone                                            |
| Arduino Nano ESP32      | the firmware (`esp32/`)  | a USB keyboard on its console only (`console-type` build); takes no remote paste |
| ZX Spectrum Next        | `.cbb`, through `cbb` on its Pi | sends and receives on demand                               |

Linux machines, Windows PCs, Macs, boards and routers are equal **members** of a **group**, and
so is a phone with the app. There is no central server, and any member may be switched off
at any time. In a group made by a phone app, that phone is the group's root (see "The phone
apps" below).

### Identifiers and ports

- **Device ID**: 128 random bits as 32 lowercase hex characters. It fits in a DNS label and
  compares the same way everywhere.
- **Member port**: CBB's one port, TCP 8764 unless the installer was given another,
  advertised in the mDNS SRV record. Every computer and small device listens there for mutual
  TLS (Macs too, D-50); phones only dial. The ALPN protocol of a connection picks
  what it gets (docs/protocol.md, section 4):
  - members and the phone app, with the member ALPN protocol and mutual TLS;
  - pairing, with its own ALPN protocol.

  One port is one rule in a firewall, and changing it is one setting.

## 4. Solution strategy

The few ideas the rest follows from:

- **Equal members, no server** (D-3). Every device holds the whole state and passes it on;
  last writer wins under a hybrid logical clock (D-14, D-85), so the group converges without
  a coordinator.
- **The group is its signed records** (D-9, D-105). A root key, on a phone's secure
  hardware or a computer, and the admin keys it names sign the records that add, rename and
  remove devices; every connection is mutual TLS 1.3 in which each side proves a member key
  those records name, and no member has a certificate.
- **Pairing by a short code or a QR code** with CPace inside TLS (D-9), so a guess costs one
  online attempt and nothing can be ground offline.
- **One port on the local network, one tunnel over the internet** (D-5, D-11, D-38). On the local network the members find each
  other by mDNS on one TCP port; over the internet they reach a hub through the group's own
  WireGuard star, optionally through a forwarder or a blind relay that hold no keys.
- **One member, one rule**: the member protocol, pairing and the records run in the Rust
  core, which `cbb` and every phone app run (D-86); Go (`cbb-helper`, the forwarder, the end
  to end tests) and the Swift and Kotlin kits keep only what is theirs. Shared vectors in
  `testdata/interop` hold them together.
- **Copies sealed end to end** (D-84). The device that copies seals each copy to the devices
  of the group that read copies and signs it, so the members that pass it on, a hub among
  them, carry it without reading or changing it, and the forwarder and the relay see even
  less.
- **Keys in hardware where the device has it** (D-44, D-47), and a group level that says
  which keys may be the root or an admin; a hub that only passes copies on needs none.

## 5. Building blocks

The parts of each implementation and what each does. The directory of each part is in
[CONTRIBUTING.md](../CONTRIBUTING.md#development).

The containers (C4 level 2): the programs of a group and how they talk.

![The containers: the programs of a computer, a phone, a small device and the hub, and how they talk](images/containers.svg)

### The service and its helper

The Rust program `cbb` (`member/`) is the one member on every device, a computer as
much as a router: the group, sync, records, seals, admitting devices, commands and the
control socket. What needs Go stays in Go, in `cbb-helper` (`cmd/cbb-helper`,
`internal/helper`): keys in the TPM, the checks of an Android phone's key attestation and of
a TPM's (`attest-android`, `attest-tpm` and the like), the session agent (the desktops'
clipboards, remote paste into desktop sessions and Windows, quick actions), TVs and the
Bluetooth keyboard.

- **Started by `cbb` only.** `cbb` starts `cbb-helper` as its child, from beside its own
  program (a build with the test hooks takes `CBB_HELPER` instead, empty for none), and talks to it only over the child's
  standard input and output, the pipes it inherits; the helper logs to its standard error,
  which goes to `cbb`'s log. No socket or pipe has a name, so no other process can ask the
  helper for anything, and above all for a signature with a device's key. Started by hand,
  on a terminal or with arguments, the helper refuses to run.
- **Checked before it starts.** The helper signs with the device's keys, so `cbb` trusts
  it no less than itself: on Unix the program, its links followed, and its folder belong
  to root, to `cbb`'s user or to the owner of `cbb`'s own program, and neither group nor
  others may write to them (`cbb`'s own folder counts as trusted); on Windows the
  installer's Program Files folder stands for that. The helper gets only the environment
  it needs: the variables that start with `CBB_` and a short list for Go, PC/SC, D-Bus
  and Windows. A release of `cbb` takes only the helper of the same release, which its
  hello names; a build that is not a release takes any.
- **Messages.** The control socket's: a JSON header on one line, then `len` bytes of
  payload (docs/protocol.md, section 8). A request carries a `seq` of `cbb`'s own; the
  helper answers it with op `reply`, the same `seq` and `done`, or with `error` and, in
  `detail`, the underlying causes, which `cbb` keeps as the error's details (shown in debug
  mode, always logged). Requests may overlap: each runs on its own, and the answers come in
  the order they end. A handler that panics fails only its own request.
- **`hello`** is the first request: the helper answers with its build and the operations it
  serves, which `cbb` logs. A `cbb` without a helper beside it, as on a router, runs
  without what the helper does.
- **Lifetime.** The end of its input tells the helper to exit, so it ends with `cbb`, also
  when `cbb` is killed. If the helper stops, `cbb` starts it again at the next request, at
  most once in two seconds.
- **Keys in hardware.** `key-new` makes a device key in the TPM where the machine has one
  (not with `CBB_TPM=off`); its answer has no blob, and says why, where the key would go into
  a file, which `cbb` then makes itself. `keys.json` keeps the blob (`tpm`, or `se` for the
  Secure Enclave keys that `cbb` makes itself on a Mac); `key-public` loads it by the
  blob and `key-sign` signs a SHA-256 digest with it, so `cbb`'s handshakes, copies and
  records are signed in the hardware and the key never leaves it. `seal` and `unseal`
  seal a secret with the TPM or the Secure Enclave as Go's `group.Sealer` does: `cbb` keeps
  the device's local key (`local.json`, which seals the sealing keys of each epoch in
  `epochs.json`) and the tunnel's keys (`tunnel.json`) sealed this way. On a Mac, which has no
  TPM, `cbb` does all of this with the Secure Enclave itself (`member/src/sekey.rs`, through
  Security.framework, the same blobs and the same sealed format as Go's `internal/sekey`),
  so there the helper holds no key.
  A YubiKey `cbb` reads itself on every system (`member/src/piv.rs`, through pcscd's socket on Linux, PCSC.framework on a Mac and winscard on
  Windows): it finds the slot by its certificate's key hash, takes the PIN and signs.
- **The keyboard and the TVs.** `keyboard`, `remote`, `peripheral-status`,
  `peripheral-paste`, `peripheral-stop` and `keyboard-layout` run Go's `internal/peripheral`,
  with the state folder and the device's name in each
  request: the helper keeps the Bluetooth keyboard on BlueZ and a TV pairing between requests,
  and `cbb` asks it only once the keyboard or a TV was set up there (`keyboard`, `tvs.json`).
  A remote paste goes to the keyboard's host or the TV the user sends pastes to before the
  watchers; one typed after its answer stops when remote paste goes off, which the helper
  reads in the same folder, or when `cbb`'s records stop taking its command, when `cbb`
  sends `peripheral-stop` (`TestAlonePeripherals`).
- **Attestation.** `attest-android`, `attest-tpm`, `tpm-evidence`, `tpm-activate` and
  `attest-status` check an Android key attestation and a TPM's evidence, which a group that
  requires attestation asks of its admins ([keys](guide/keys.md#require-attestation); `internal/attest`).
- **The way over VLESS.** `cbb` makes it itself, over XHTTP (`member/src/vless.rs`); the
  helper has no part in it (D-91).
- **The agent.** `cbb agent`, which the user's session starts, links that session's clipboard
  with the service: it starts its own `cbb-helper`, with the session's whole environment (its
  display and D-Bus), and asks it `agent` with the service's socket. The helper runs the Go
  agent (`internal/agent`: Wayland and X11, the Mac's and Windows' pasteboard, Windows' remote
  paste target, the session's quick actions), a client of the control socket, and answers
  when it ends; the end of its input ends it, so it ends with the agent (`TestAloneAgent`).
  On Windows and a Mac the agent logs to its own file.
- **The clients' operations.** The service takes what the command line and the desktops'
  agents ask on the control socket: `status`, `devices`, `config` (the largest
  copy, `limits` in its state), `copy` and `paste`, the watchers' `watch`, `clipboard`,
  `copied` and `write`, and images and files: `copy_media`, `copied_media` and `paste_media`
  with their `part` and `data` messages. It keeps and serves the blobs of media copies
  (`features: ["media"]`), fetches a copy whole before it writes it to a watcher that takes
  it, and gives the other watchers its text. `TestAloneClients` drives these operations
  through Go's control client (`internal/control`).
- **The group's root and its admins.** `cbb new` makes a group with this computer as its
  root: the root key and the member key go into the TPM or the Secure Enclave where the
  computer has one, and otherwise into files readable only by the service
  (`member/src/founding.rs`). Its hello
  carries the capabilities its own device record names (or, before it has one, its `-caps`
  flag, all three by default and `admin` and `dials` for the ZX Next's Pi); with `dials` it
  dials the members with a higher device ID; without it, it publishes `r=listen` and waits.
  On the root or an admin it takes `remove`, `rename`, `freeze`, `thaw`, `resolve`, `make_admin`,
  `take_admin`, `key_level`, `ttl`, `mute` and `unmute` of another
  device (a command from the core's `manage::order`), and `pair`, a pairing window that a new device dials (`cbb pair`, the core's admission),
  each a record signed with the root's key or an admin key the records name. Another computer
  joins, syncs and takes each record (`TestAloneRoot`). `cbb pair` opens the home window: a six-digit code, `p=1` and the
  window's ID in its mDNS record, one attempt at a time, closed by three failed ones, after
  five minutes or once a device joined. Its member port then offers both ALPN protocols,
  `cbb/4` and `cbb-pair/3`, and takes the joiner's key container; the negotiated protocol
  decides after the handshake whether the member key is checked against the records or the
  core's admission plays the exchange (`Admission::accept`, `TestAloneRootWindow`). A computer becomes an admin
  only with the admin key it offered, with its proof over the pairing session, when it
  paired with the root: the root keeps that key by device (`offered.json`) and `make_admin`
  writes it into the device's record (D-118); `take_admin` (`cbb admin -revoke`) is the core's take-back
  (`RecordSet::take_back`): the device stays in the group without the key, which is never an admin
  again. The root changes only
  with the group's recovery key (rule 33, D-117): `take_over`, `takeover_delay` and
  `hand_over` answer an error that points to `cbb recovery`, and an admin keeps its rights
  (`TestAloneTakeover`). `recover` takes the sheet's text or its QR code's
  (`cbb_core::sheet`), checks it against the group's recovery keys, leaves out the devices
  `-leave` names, makes a new root key and writes the change of root with both halves of the
  recovery key, then restarts to sign with the new key; a device the records name the root
  already is refused, and the other members follow the new root (`TestAloneRecovery`). With
  `-yubikey` it opens the secret sealed on the card instead (`cbb_core::sheet::yubikey`).
- **The hub.** A computer, router or board that is not frozen (`State::may_be_hub`;
  `member/src/live/away.rs`; docs/protocol.md, section 11) is a hub while its **Hub** setting
  (the file `hub-allow`, `member/src/huballow.rs`, on at join, gone on leave) and sync over the
  internet are on: the hub's loop makes it one at the project's forwarder with no command
  (`Live::auto_hub`, a minute between failed tries; `CBB_TEST_AUTO_HUB=off` in tests that make
  their hubs one by one), and stops it once the setting is off. `cbb global hub` or a `hub`
  command makes it one at once with the given settings and turns the setting on; stopping the
  hub, here or by a command, or moving it away turns it off, and nobody goes through the device
  until it is on again. The state in `tunnel.json` becomes a hub's, with its port, addresses,
  obfuscation and forwarder. A device with sync over the internet on
  sends each possible hub `tunnel` (t 15) with its key toward that hub and the tag of the
  connection's exported pre-shared key, on the local network or at the group's relay alike; the hub keeps
  the key (`away/held.rs`) and answers with its offer, which no hub passes on to another
  (A-22). The hub serves while no hub above it in the records' order said it serves (`hubs`,
  t 16), and again a minute after it lost the last such hub (`CBB_TEST_STANDBY_GRACE` in
  tests): GotaTun through `hub.rs` on the UDP port (8764 when none is set), one tunnel per
  pre-shared key it accepts of each client, each tunneled TCP connection to the member port
  passed to a loopback listener of its own, where the node takes it only from the device
  whose tunnel address it came from. Its key changes with the period of its forwarder's face,
  the next key offered ahead (`Away::rotate_live`). Hub commands go through the core's
  `Order::Hub`, signed and sealed to the receiver: field 10 names the hub by its address and
  member key, field 11 the forwarders with the pins the root signs (D-121); `hub off -on`
  sends a stop order, after which the hub sends its clients `moved`. `move` makes the new
  hub one and keeps serving its clients until the new hub serves and then up to five minutes,
  while they meet the new hub on the local network or at the relay (option C of D-122, `TestMoveHub`;
  `CBB_TEST_MOVE_LINGER` in tests). A hub with a forwarder registers with the hubs'
  credential of the forwarder's face (`TestAloneHubCredential`), keeps the forwarder's VLESS
  settings once the registration returns them and sends the members connected the offer with
  them on their connections, which stay up; VLESS brings AmneziaWG (`TestAloneHubVLESS`). The root signs the `hubs`
  record and sends `away-off` (`Order::AwayOff`) to another device. `hub -on DEVICE
  -forward-only` on the root signs the device's record with `forward_only` first; an
  admin's is refused (D-122). Such a member takes the hub command, seals no
  copies and refuses paste and action commands (`TestAloneForwardOnly`). A computer with sync
  over the internet off keeps the Hub setting a hub command turns on and refuses it with the
  word `hub_off`: it becomes a hub once its own user turns sync over the internet on. The
  sender's app turns the word into advice, and the device keeps the refusal as a notice for
  its own user (D-139).
- **The server credentials.** `faces.rs` keeps the format's credentials
  (`blind::credential`, signed by `Credential::sign`): `server-credentials.cbor` keeps the
  current period's, checked against the set (the period by the current root, a server key
  by a member's key, the lists by the period key or a listed admin); the server key is
  derived from the device's own `server-secret` and the period's tag
  (`blind::alias::server_key`), so it needs no key store, and the root keeps its period key
  in `period-key`. Peers get them in message `member-credentials` (t 11) when a connection
  opens, and the mesh brings them up to date when the set changes and on the sealing key's
  beat. Each server gets a face of its own (A-55): the root makes a period for each server's
  pin (the project's relay, forwarder and push service, the group's own relays, and the
  forwarders of its hubs, which the root keeps in `hub-forwarders.json` from its `hub`
  commands and its own hub; D-121), and every message `credentials` names the server it is
  for. A hub of 0.6 serves with a key of its own for each period of its forwarder's face
  (protocol section 11, "The hub's key"; `Away::rotate_live`).
- **Push.** The mesh drives the push sender (`pusher.rs`) through its
  seam (`mesh/push.rs`): message `push` (t 28) from a phone or a computer over its own
  connection is its registration, kept in `push.cbor` (each device's message as it came) and
  taken again after a restart; a connection that opens gets its `push-renew` messages (t 29)
  and marks the device connected; a removed or frozen device's registration goes when the
  set changes; a copy made here (the origin) or received by a device with the `hub` right is
  offered to the sender with `push::copy_body`. The push service's face is the group's face
  toward the service's pin in the newest `keys.json` (use `push`): the current period's
  server key and its hubs' and members' credentials, and the previous period's face, kept
  until it expires for the registrations made under it and never for a new one. The phones'
  events (rule 33: a device joined or was removed, the root changed, a device's own record
  changed, the group stopped) come from the records
  applied, each with the first 16 bytes of its record's ID as its ID, sent by a hub, else
  the root's or an admin's device ([core API](core-api.md), "Push"). `mesh::push_e2e` runs it
  end to end: three members, a push service with a fake platform that `keys.json` names, a
  device that registers and goes away, one body for a copy (from the origin or the hub) and
  one for a removal, none while it is connected, each opened under its registration, and a
  send under a replaced registration answered `stale`.
- **The relay.** The root sets the group's blind relays (`cbb global relay`, the operation
  `relay`) and signs them for the whole group (`member/src/live/relays.rs`). With the user's
  consent, `tunnel.json` keeps only the device's keys and the relay (`default` for
  the project's, whose pins are the newest `keys.json`'s for `cbb.tools:8765` or the built-in
  ones). The run loop keeps the phones' link (`relay.rs`) running in place of the hubs
  (`away/meet.rs`): it registers once the members' credential lists the device's server key,
  with the credentials, and registers again when they change. A connection the relay brings
  to dial is dialed through its loopback port; a call comes to a loopback port of its own,
  where the node serves it only when the key container holds the key of the device the relay
  said calls.
  Status shows the link (`TestAloneRelay`, `TestAloneRelayRoot`). When the
  project's relay fails, the device fetches the newest `keys.json` and `entries.json` through
  the mirror at the relay's address (at most every ten minutes) and, unless the relay showed
  a key it does not know, moves to the next address `entries.json` or DNS gives, keeping it in
  `tunnel.json` (`TestAloneRelayProject`). A hub registers with its forwarder with the
  period's hubs' credential once it lists the hub's server key, showing the server key's
  certificate and that credential alone, and registers again at once when a newer one comes; it serves its clients with a key of
  its own for each period, which its offers carry ahead of time (`Away::rotate_live`,
  `TestAloneHubCredential`). A hub makes remote invitations (`member/src/away/invite.rs`): a guest key and preshared key in the invitation, a guest
  peer in the hub, and a pairing window on the invitation's secret whose admin confirms the
  device (`Joining`, `answer`); the hub's connections from a guest go to a loopback port of
  their own, where only the window's pairing and then the admitted device's member
  connection are served, and the guest goes once the hub answered that device's key, two
  minutes after it was admitted at most (`TestAloneInvite`). A member joins with an
  invitation (`cbb pair -invite`) through the guest tunnel, turns sync over the internet on with
  the join, and keeps the invitation in `invite-guest` until its service has offered its own
  key to the hub through the guest tunnel and the hub's offer came, ten minutes at most
  (`TestAloneJoinInvite`).

#### Who talks to the service

The command line, the desktop connector and the console helper speak JSON on the control and
admin sockets, which the system's file rights guard (docs/protocol.md, section 8). The desktop
apps speak the app API on the same sockets (docs/api.md, "The engine in the service"), and
there the service also asks the system which program connected: only CBB's own programs,
signed by the same Apple team or Windows certificate as the service, or in an unsigned build
put beside it by the administrator, get answers. A debug build of an unsigned service (`cargo
build` without `--release`) takes every program of a user in the socket's group, as on Linux, so
that a developer runs the app from Xcode or Visual Studio with nothing to sign; a release build
never carries this. A program of a user in the socket's group that
is not CBB's cannot drive the service through the API, even with the person's confirmation, nor
take the remote pastes or quick actions a JSON watcher offers to receive. On Linux and the other
Unix systems nothing ties a program to its connection or keeps another program's code out of
CBB's, so there the socket's group decides alone: every program of a user in it counts as CBB's
(threat model, "Residual risks").

### Linux components

Connect Beyond Borders for Linux is one program that runs as up to three processes with different rights
and lifetimes. The installer enables what the device needs.

#### 1. Service

- A system service that runs from boot as its own system user `cbb`, with or without
  a desktop.
- Network, group, discovery, the shared address, sync and the current text. It keeps the
  identity and the clock mark in its state directory (`/var/lib/cbb`) and listens on
  a member port chosen at start. Of two members that dial, the one with the lower device ID
  dials the other, so they make one connection; a member keeps dialing a member it finds,
  waiting up to 30 seconds between attempts, at the addresses and port that discovery last
  saw. It notices that the machine slept when the clock that counts sleep moves further than
  the one that does not, and then rejoins. At most 16 connections to the member port may be
  in their TLS handshake or a pairing attempt at once, at most 4 of them from one device's
  address (docs/protocol.md, section 4). These limits count addresses, which a device on
  the local network may hold several of: such a device can still fill the slots for as long
  as it keeps doing so, which delays members and pairing on that network but gives it no
  access, and the member's own dial loops and connections already up are not affected.
  Errors such as running out of file descriptors only pause the accept loops. On stop it sends the mDNS goodbyes first, then
  the member goodbyes.
- Local control socket `/run/cbb/control.sock`, mode 0660, group `cbb`: the
  kernel admits only root and members of that group. It is made in a private directory and
  moved into place, so it is never reachable with a wider mode. The installer adds the desktop or tmux
  user to the group. That group is for the clipboard only: everything that changes the group
  goes to the admin socket `admin.sock` next to it, mode 0600 (on Windows a directory that
  only the system and administrators enter), so only root reaches it (D-62). A program that
  runs as a user of the group, a browser exploit for example, cannot admit a device of its
  own, remove one, or turn on sync over the internet. Nor does it get another user's remote
  pastes and actions: the service reads the user of each paste target and agent from the
  system and hands them only to the user at the screen, the console only to root
  (docs/protocol.md, section 8). Each message is a JSON header on one line followed by the raw text.
  Commands send one request and read the answers; a desktop connector keeps its connection
  open to receive writes and report copies. Its watch request carries what the clipboard
  holds; a write that no connector got, such as the group's text at boot, goes to the next
  one that connects, if it is still the member's own text.
- Command line: `cbb copy` (standard input to the group), `cbb paste` (the
  member's own clipboard text to standard output), `cbb new`, `cbb pair`,
  `remove`, `status` (which lists the group's devices too). `cbb new` creates a group; `cbb
  pair` opens a pairing window on the root or an admin, and `cbb pair -code` joins one from a
  device in no group.
  `cbb pair -code` finds the member with an open pairing window by its TXT record, or uses
  the address that `cbb pair` prints, for networks where multicast does not pass. It talks to
  one member only, tries that member's addresses (IPv4 first, link-local last) until one
  answers, and stops after the first attempt in which the other side could check the code,
  so a device that only pretends to pair gets one guess at most. When more than one device
  announces a window, it asks for the address. Hanging up cancels it, and it gives up after
  two minutes.
- tmux: copying in tmux copy mode goes to the group (`copy-command`), and a key binding
  pastes the member's own clipboard text into any program inside tmux. The binding runs
  `cbb paste -terminal`, so that a text from another device cannot drive the terminal or the
  shell: no control characters (an escape could end bracketed paste and run the rest), only
  the first line, no final line feed, and never a secret. A login snippet starts tmux on the
  text console.

#### 2. Desktop connector

- A user process started with any graphical session: a systemd user unit bound to
  `graphical-session.target` where the desktop starts it (GNOME, KDE Plasma), which the
  installer restarts in each running session after an update; XDG autostart elsewhere, which
  nearly every desktop supports (the entry is hidden where the unit runs, and a lock in the
  user's runtime directory keeps it to one agent a session). It links the desktop clipboard to the
  service over the control socket. When the display connection drops, it reconnects with a
  backoff, and exits only when the session is gone.
- Clipboard access, chosen automatically, in pure Go:

  | Desktop                                                                  | Access                                                    |
  |--------------------------------------------------------------------------|-----------------------------------------------------------|
  | Wayland with `ext-data-control-v1` or `wlr-data-control` (KDE, sway, Hyprland, labwc, Wayfire, COSMIC) | the data-control protocol |
  | X11 (XFCE, LXQt, MATE, Openbox, …)                                       | X11 selections, change events from XFixes                 |
  | GNOME and other Wayland desktops without data-control                    | X11 selections through XWayland (expected to work on GNOME, see the open questions; best effort elsewhere) |

- Only the regular clipboard is watched; mouse selections are not sent to the group. A
  received text goes into both the clipboard and the primary selection, so Ctrl+V works in
  applications, and Shift+Insert and the middle mouse button work in terminals.

#### 3. Console helper

The console helper puts remote pastes into the active text console ("Remote paste"). It is
`cbb paste-helper console`, run by the `cbb-console` unit, which `install.sh --console`
installs:

- It runs as root with `CAP_SYS_ADMIN` as its only capability, because only that may type
  into a console, and talks to the service over the control socket; it listens on nothing.
- It types with TIOCSTI into the active virtual console, as if typed there, and only into a
  text console a user is logged in on: never into a login prompt, a graphical session's
  console or a locked one (`member/src/pastehelper.rs`).
- The device's user allows consoles first (`cbb paste-receive on -console`).

### macOS

- **Service**: the same service as on Linux, as a LaunchDaemon under a hidden service account.
  macOS grants local network access to daemons without a prompt. It listens on UDP 5353
  for mDNS (D-32), and dials and takes connections like the other computers, from the
  local network only. It may create a group and be an admin. `install.sh` lists the
  service in the application firewall (`socketfilterfw --add` and `--unblockapp`), and
  `uninstall.sh` takes it away; `CBB_FIREWALL=no` leaves the firewall alone.
- **Pasteboard agent**: a LaunchAgent in the user's session, linked to the service over a
  local socket. It checks the pasteboard change counter every 0.5 seconds on the main thread
  and reads the text only after a change.
- Skips items marked by password managers: `org.nspasteboard.ConcealedType`,
  `org.nspasteboard.TransientType`, `org.nspasteboard.AutoGeneratedType` and the older
  markers listed on nspasteboard.org.
- Items that arrive through Universal Clipboard are relayed to Linux, marked
  `universal-clipboard`; they do not count as a computer's copy for the iPhone button.
  Received secrets are written with `org.nspasteboard.ConcealedType` and for the current host
  only, so clipboard histories skip them and they do not travel over Universal Clipboard.
- Finds the members with the service's own mDNS code and trusts only the member keys the
  group's records name, in its own state; the system keychain is not changed.
- Installing needs administrator rights once. The Mac app (`apps/macos`) adds a window and
  a menu bar item over the control socket, and is the Mac's remote paste target.
- Logs: `/Library/Logs/cbb/service.log` and
  `~/Library/Logs/cbb/agent.log`, written by the service and the agent as on
  Windows, each line after the time, each moved to `.1` at 1 MiB; a crash lands in the
  same file.

### Windows

- **Service**: the same service as on Linux, as a Windows service (`cbb.exe service`) under
  the virtual account `NT SERVICE\cbb`, with only `SeChangeNotifyPrivilege`, and
  restarted by the service manager when it fails. It listens like a Linux member, with
  `windows` as its system. Its data is
  in `ProgramData\cbb` (`state`, `logs`, `run`), owned by administrators with an
  access list for the system, administrators and the service only; the port is `CBB_PORT` in
  the service's environment.
- **Control socket**: an AF_UNIX socket, `ProgramData\cbb\run\control.sock`.
  Windows lets a client connect only with write access to the socket file, which inherits the
  protected access list the service gives `run` before it listens: the system,
  administrators, the service, the local `cbb` group, and each member of the group
  by its own SID as the service finds them at start, so a user just added connects without
  signing in again.
- **Clipboard agent**: `cbbw.exe agent`, the same program linked without a console window,
  started at every sign-in from the `Run` key of the machine, once per session (a named
  mutex). It polls the clipboard sequence number every 0.5 seconds, like the Mac, and opens
  the clipboard only after a change, from one thread with a message-only window. It reads
  `CF_UNICODETEXT`; text ends at the first NUL, and CR LF becomes LF (and back when it
  writes).
- **Secrets**: an item with `ExcludeClipboardContentFromMonitorProcessing` or
  `Clipboard Viewer Ignore`, or with `CanIncludeInClipboardHistory` set to 0, is a secret.
  Received secrets are written with all of these and `CanUploadToCloudClipboard` set to 0, so
  the clipboard history, the cloud clipboard and other monitors skip them.
- **mDNS**: the service (the `mdns-sd` crate, `member/src/discovery.rs`) shares UDP 5353
  with the DNS Client service through `SO_REUSEADDR`.
- **Installer**: `install.ps1` (or `get.ps1`, which checks a release against
  `SHA256SUMS`) needs an administrator once. It allows TCP 8764 and UDP 5353 for `cbb.exe`
  from the local subnet in Windows Firewall, in rules of the group `cbb` that
  it and `uninstall.ps1` remove, and registers the uninstaller in Settings, Apps.
- Logs: `ProgramData\cbb\logs\service.log` and
  `LocalAppData\cbb\agent.log`, each moved to `.1` at 1 MiB.

### The phone apps

The phone apps hold keys, sign, run CPace and accept connections, and in a group that an app
creates the phone is the root of the group (D-34 to D-36, D-105; the wire side is section 9 of
[protocol.md](protocol.md)):

- The app creates the group's first root key in the Secure Enclave (iPhone), StrongBox or
  Keystore (Android) or HUKS (HarmonyOS): a P-256 key that cannot be exported, which signs
  only after the user's presence. Only the root and the admins it names admit devices; a
  computer holds an admin key only when the root makes it an admin, so a stolen computer
  cannot add devices.
- A new device joins the phone: "Add a device" opens a home window on the phone and shows its
  six digits and QR code; a phone scans the code, and a computer types the digits
  (`cbb pair -code`) and finds the window by mDNS; the two run CPace with the window's secret,
  and the phone sends the Welcome with the new device's record (protocol section 6, "The
  window and who dials").
- Every computer is then a member without an admin key; computers still publish themselves.
  A small device takes part the same way.
- Removing a device needs the root or an admin. Losing the root phone is covered by the
  recovery key, and a second admin phone is an equal admin with a key of its own; see
  "Admin phones, the devices list and revocation" below.
- The app syncs while it is open and through its "Sync clipboard" action (Back Tap or the
  Action button on the iPhone); on Android a foreground service receives by itself, and an
  accessibility service or one tap sends ([apps.md](apps.md)). Background sync stays
  impossible on iOS.
- A group that a computer created stays for users without a phone app (["without the
  app"](guide/without-app.md)).
- Every phone app syncs through the same member: `cbb`'s node in the Rust core,
  which runs in the app's process (`ffi/`, docs/core-api.md, "The member"; D-86). The
  iPhone, Android and Aurora apps keep only what is theirs: their keys and the prompts that
  unlock them, the prompts before the records they sign, finding the computers on the network
  (Bonjour, NSD) and handing their addresses in, and the tunnel. One implementation of the
  member protocol, the records, the clipboard rule and the button then serves every phone, and
  the kits' tests drive it through `ffi/`.

### Watches

A watch is a device of the group, though not yet a member: it holds no member key, and the
watch app shows what its phone pushes to it (the group, its devices and events, the sync
switches) and sends the phone the switches for sync and for sync over the internet, which the
phone applies as its own switches do ([apps.md](apps.md), Apple Watch and Wear OS). The root
makes a watch an admin by a button, as any device, with the key the watch keeps in its Secure
Enclave and a phone's powers; it is never a hub. An admin watch signs on the wrist: its phone
hands it the whole message of each record or command, the watch shows what it says and signs,
and the phone sends it on (D-140; [protocol](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md),
section 10, "Watches").

#### Its own way to the group

watchOS gives an ordinary app no sockets: no TCP or TLS to the members, no Bonjour, no
listening, only `URLSession` and WatchConnectivity to its paired iPhone (Apple's TN3135;
low-level networking is for audio streaming apps only). So a watch works through its iPhone
today. A watch as a member, or as the group's root, needs a way to the group over HTTPS, which
a prototype tries first (D-140).

#### Notifications

The phone app notifies of the group's events, and iOS and Wear OS show them on the watch: a
device added or removed, an admin made, frozen or unfrozen, the group's root changed, the hub
unreachable while syncing over the internet, a remote paste received or refused. Each is a setting.

#### Delivery

On Android the foreground service receives the events by itself, so the watch hears of them
at once. On the iPhone the app has no background sync and learns of events only when it
syncs. To make it prompt, a member (the hub, else the root or an admin) wakes the phone with a
push whose content is sealed to the phone's key and opened only on the phone (a Notification
Service Extension on the iPhone); Apple sees that a push was sent, and when, but nothing in it
(D-74). The push goes through the project's push service at `cbb.tools` (`member/src/pushd`:
Apple, Firebase and UnifiedPush), since only the app's developer holds the key for Apple's
push service. The user agrees to it first, after being told what the platform and `cbb.tools`
learn (the push token, the sending member's address and the time of each push), with the
item "Turn on notifications" on the iPhone, which says it before the system's prompt ("Notify me when the app is closed" on Android); without it, iPhone notifications come with the
next sync or a background refresh. The lock screen shows the full text, and the app points to
the system setting that hides previews until the phone is unlocked.

### The one button

Devices that always listen (computers and small devices, whose watcher reports every copy)
work with the group's buffer as their own: their clipboard always equals it, so what they
copy goes to the group, and each copy that becomes the group's current one comes into their
clipboard while it lives (the sync model below). How long a copy lives is the group's
setting, which the root (or an admin) sets with `cbb ttl` or on a phone and every device
stamps on the copies it makes (D-129): an ordinary copy 5 minutes by default (1 minute to 1
hour), a secret 60 seconds by default (5 seconds to 1 minute). A phone listens only
sometimes, since Android and iOS let an app read the clipboard only while it is on screen, so
it follows two rules of its own (D-128):

1. **The gesture swaps.** One button (a tap, the Action button or Back Tap on the iPhone, a
   double tap, the quick tile or the share action where the phone offers one) always swaps
   the phone's own clipboard and the group's buffer: the phone's text goes to the group as a
   copy, and the group's text comes into the phone's clipboard. There is no time rule and no
   guess at which is newer; what the phone's own clipboard holds is the person's business. A
   phone whose clipboard is empty, or holds the group's text already, only takes the
   group's text, so a gesture never empties the group's buffer. A password or other secret
   swaps like any text and keeps its secret mark.
2. **Opening the app makes the phone listen like the others.** When the app starts or comes
   back from the background (both alike), the phone works as a device that always listens
   while it is on screen; closing it and sending it to the background are alike too, and the
   phone then works with its own clipboard again. Opening swaps nothing: a phone whose clipboard changed since the app last saw it (the system's
   change count, read without the text; on Android and Aurora OS, which have none, the text the
   app last saw, kept in memory only, so that the first opening after a start sends what the
   clipboard holds) sends that copy, as a watcher reports a copy, and
   otherwise it takes the group's buffer, so a phone that copied nothing never sends back an
   old text. Like any listening device it follows its sync mode: in the mode send an opening
   takes nothing, in the mode receive it sends nothing. A group copy that waited and so did not reach the phone's clipboard is not lost
   silently: the app shows the last copy that came, with its device, and takes it into the
   clipboard with one tap. The line shows only while that copy is not in the phone's
   clipboard: it hides when the person takes it, when a newer copy comes, and at once when
   the copy's own lifetime runs out. Coming back from the system's own windows (the notification shade, a
   fingerprint or Face ID prompt, a permission dialog, a rotation) is not an opening.

What the app itself wrote into the phone's clipboard is never a new copy (no echo), and every
phone app tells its own write the same way, as the computers do: right after writing, it notes
the clipboard's change mark and the key of what it wrote, as the core compares copies (a text by
itself, an image by the hash of the file the group sent). While the mark is unchanged, the button
and the opening hand the core that key without reading the clipboard, so an image the app put
there is never read back, encoded anew or refused, and never goes out again. The marks are the
iPhone's change count, the time Android stamps on a clip (an image the app wrote also by its
address, which only the app hands out) and a count of the HarmonyOS pasteboard's change events;
Aurora OS gives no reliable mark, so the app knows its own image by the key the clipboard gives
back. A clipboard holding something the button does not send from it (files, or another type)
stays as it is, and the app says so in one sentence; files go to the group through sharing. On the
iPhone the button is the system's Paste button, which iOS lets read the clipboard without
asking, and the "CBB: sync" shortcut takes its text from Shortcuts' "Get Clipboard"; reading
the clipboard when the app opens and while it is on screen asks the person to allow pasting
unless they allowed CBB to paste from other apps in Settings, so the app explains that
setting.

### The server with mailboxes

`mailbox/` is a Rust library and the program `cbb-mailbox`. Only the [format](mailbox.md) ties it to
the core: it links nothing of the group's code. A blocking thread serves each connection, and the
long *live* ones move to a few poll loops. `Gate` charges everything to its source, `Boxes` keeps
the mailboxes and the items on the disk, and `beside` runs the server for the service of a hub over
standard input and output.

### Build

- `cbb` is Rust (`member/` on `core/`). `packaging/build.sh` builds it for each target of a
  release: `linux/amd64`, `linux/arm64` and `linux/arm` (ARMv7 and ARMv6) as static musl
  programs; `freebsd/amd64`, `freebsd/arm64`, `windows/amd64` and `windows/arm64` linked with
  zig (`cargo-zigbuild`), Windows' as `cbb.exe` and `cbbw.exe`, the same program without a
  console window; `darwin/amd64` and `darwin/arm64` on a Mac. The routers' `linux/mips` and
  `linux/mipsle` come from `packaging/mips.sh`, without sync over the internet.
- Go builds `cbb-helper` and the forwarder `cbb-forward` with `CGO_ENABLED=0`, except on a Mac,
  where the pasteboard code (`internal/pasteboard`) uses cgo with a small Objective-C file, so
  CI builds the macOS targets on macOS runners. Every archive but the routers' carries
  `cbb-helper`, built with the same version, since a release `cbb` takes only a helper of its
  own release.
- The tray app (`apps/desktop`) goes in the Windows archives and, built with cgo on a runner
  of each architecture for GTK 4 and WebKitGTK, in the `linux/amd64` and `linux/arm64`
  archives.
- The Raspberry Pi Zero W (ARMv6) runs Raspberry Pi OS. Connect Beyond Borders does not depend
  on distribution specifics. The systemd units use directives from systemd 248 and later and
  are checked with `systemd-analyze verify`.
- Third-party code: each archive carries the licences of the crates it is built from
  (`packaging/notices.sh`). Code copied into the repository lives under a `third_party/`
  directory beside the code that uses it, with its licence, such as the CPace implementation
  in `core/src/third_party/cpace`.

## 6. Runtime view

How the parts work together: joining, finding each other, syncing, the content of a copy,
sync over the internet, the admins, and remote paste.

### Group and pairing

- **Who admits whom.** With the phone app, the phone opens a pairing window and the computer
  joins it (section 6 of the protocol, "The window and who dials"). In a group a computer
  created, `cbb new` on the first computer creates it, and every further device joins a window
  that `cbb pair` opens on the root or an admin, which shows a six-digit code to type on the
  new computer (`cbb pair -code`) and a QR code for a phone.
- **Creating the group**: `cbb new` on a computer that is in no group creates it: the group's
  first root key, the recovery key and the root's first records.
  That computer is the group's root; any computer, a Mac included, may create a group.
- **Keys, not certificates** (D-105): every member has its own P-256 member key, and the
  group's records say which keys are its devices, which are admins and which is the root
  (protocol section 10). TLS 1.3 only, with the ALPN protocol `cbb/4`; each side presents its
  member key in a fixed key container that no reader takes as a certificate, and a member
  takes a peer only when the records name its key and no removal does. A client checks that
  the key is the device it found in discovery. Nothing expires with a clock: a Raspberry Pi
  that boots with a clock years behind real time still connects.
- **Identity**: each device keeps its member key (or the handle of a key in the TPM or the
  Secure Enclave) and, on the root and the admins, their root or admin key in `keys.json`,
  readable only by the service in its state directory, beside the group's records
  (`group.cbor`). Each file is replaced in one
  step, so a crash leaves the old one or the new one.
- **Joining a computer from an admin**: `cbb pair` on the root or an admin computer opens a
  home window for five minutes and shows its six digits and its QR code (one attempt at a
  time, closed after a success or the third failed attempt). On the new device the user runs
  `cbb pair -code` and types the digits (read from the terminal or standard input, never from
  the command line, where other users of the machine could read them); it finds the window by
  mDNS. The new device connects to the member's port with the ALPN protocol `cbb-pair/3` and
  presents the key container of the key it will keep. The two run the CPace
  password-authenticated key exchange (CPACE-X25519-SHA512) with the window's secret, bound to
  the TLS session by an exporter and to both keys, and confirm it, the new device first. An
  attacker gets one guess per attempt and no offline attack; a relay between two TLS sessions
  fails. An attempt that reaches the exchange and does not succeed counts as a failure. The
  new member then receives, over the TLS session that CPace authenticated, the Welcome: the
  group's records with its own record, the root and recovery keys and the others' keys, under a
  tag of the exchange, and checks them (protocol section 6, "Pairing in 0.6"). Sending the
  Welcome is the point of no return: the window then records the device and closes, and
  reports whether the device confirmed that it stored its identity. Errors travel as short
  codes, never as text, so a device that has not proved it knows the secret cannot put words in
  front of the user.
- **Devices and revocation**: `cbb status` lists the members;
  `cbb remove <name>` removes one. A removal is a signed record that spreads to every
  member, which then refuses the removed key. The records and the list are
  described in "Admin phones, the devices list and revocation" below.
- **Leaving the group** (D-83): `sudo cbb leave` takes a computer out of its group. The
  service stops the group, deletes the group's files from its state directory
  (`group.cbor` with the records, `keys.json` with the device's keys, or the TPM's and the
  Secure Enclave's blobs of them, which open nothing without the file; `local.json` and the
  sealing keys of `epochs.json`, the credentials and the keys for the servers,
  `tunnel.json`, the entry points, the known networks, the cache of images and
  files, the logs of remote pastes and actions, `attest-status.json`, a group left before
  0.6), turns remote paste and the quick actions off, and restarts in no group, from which
  `cbb pair` or `cbb new` goes on. Sync on or off, the limits, the TVs and the update
  settings stay. The group's root leaves alone, or with `-force` (D-138), which removes every
  other device first: it lists them and asks, signs a removal of each, and the service hands
  those removals to the devices connected at that moment, which drop the group and show that
  they were removed, waits up to 10 seconds (`leave::FAREWELL_WAIT`) for each to take them
  and answer, then leaves and prints who learned it and who missed it (`Mesh::farewell`: while
  it runs the members do not hang up on the removed peers, and a removed peer is given its own
  removal and nothing else, as `RecordSet::for_peer` does). A device that was off keeps the
  group until it leaves, or until it takes the group with the recovery sheet (`cbb recovery`
  makes it the root of what is left), since no record reached it; a device that took its
  removal cannot take the group, as recovery refuses a removed device. Without the service
  `cbb leave -force` warns that no device learns it. The apps ask the same, in one question that names the devices,
  and `group.leave` takes `remove_all` (`group.proto`, docs/api.md). A removed device and one whose group file is damaged leave the same way; a removed
  device need not learn that it was removed, since the group refuses it and gives it no
  records (protocol section 10, "Exchange in the member protocol").
  `cbb leave` does it through the service, or by
  itself when the service does not run. The phones, the tray app and the Mac app have a
  "Leave the group" button in their Settings (docs/apps.md). A device other than the main one first tells the devices connected then that it leaves, with a word signed by its member key, and they pass it on and drop the device from their lists (D-153); one that leaves with none connected stays listed until an admin removes it.
  Every device deletes its member key when it leaves, and the next group knows it by a new
  one: removing its old entry revoked the old key, and a group never takes a removed key
  back. An admitter refuses a removed key before it writes anything, and the joiner hears
  `taken` (pairing error 8). An Android phone that left with an older version, which kept
  its member key, makes a new one the next time the app opens outside a group.

### Discovery

- Members advertise `<device ID>._cbb._tcp.local` with SRV, TXT (the protocol
  version `v=1`; the group tag `g=`, the first 8 bytes of the group ID in hex, so the members
  of another group are ignored; and `p=1` while a pairing window is open)
  and A/AAAA records under their own host label `cb-<device ID>.local`, never the system
  host name. Members that do not dial publish with `r=listen`.
- Computers run CBB's own small mDNS responder, which shares UDP port 5353 with
  avahi-daemon or systemd-resolved; a CI job checks that avahi browses and resolves it. On
  FreeBSD a socket shares a port only with the sockets of its own user unless root opened
  it, so the rc.d script starts `cbb service -user cbb` as root: it opens the
  mDNS sockets, then runs as its user, and shares the port with avahi. OPNsense's
  mdns-repeater sets no `SO_REUSEPORT`, so it and the service cannot both hold 5353; the
  service's error names the program that holds it. It
  answers each query with the addresses of the interface the query arrived on, and with an
  NSEC record when the name has no address of the asked type, so a resolver does not wait
  for it. Records that name a host (SRV, A, AAAA) live 120 seconds, PTR and TXT 75 minutes.
  The member announces its records twice at start and after every change, and sends
  goodbyes, without the cache-flush bit, for addresses that go away and for everything when
  it stops. A record is multicast at most once a second on an interface, and
  a legacy unicast resolver gets a few answers a second at most. Packets are read record by
  record, so a record Connect Beyond Borders cannot read, such as an Apple device's instance name with a
  dot in it, costs only itself. It browses at growing intervals, listing the members it
  knows as known answers, and from 1 s again when it loses a member; when it finds a member it did not have, it
  announces itself once more, as that member may have lost it too and browse only minutes
  later. It asks again for the records of the members it found at 80,
  85, 90 and 95 percent of their lifetime, so they do not expire while the members are
  there. A received record lives no longer than CBB's own records of its type, and
  only names in the form of device IDs count as members. Names are not probed: device IDs
  are random. Macs
  publish and browse with the same code, as computers; a test on macOS showed that it shares port 5353 with
  mDNSResponder and that the system's `dns-sd` sees what it publishes, so no Bonjour
  binding is needed.
- Members connect to the addresses from discovery, never by resolving a `.local` name: a
  static Linux binary cannot resolve `.local` itself. Peers are authenticated by the member
  keys the group's records name, not by name. A group is small: of two members with the capability `dials` the
  one with the lower device ID dials, and the other dials as well when no connection has
  come up within 30 seconds, so a firewall that keeps the first out does not keep them
  apart; a member without `dials` is dialed by every member, and phones
  dial every member. With any one member on, the phones sync with it.
- Only private IPv4, unique-local and link-local IPv6 addresses are published.
- **Known networks** (D-63). A member publishes itself, and takes connections on the
  member port, only on networks where it met its group: where it created or joined the
  group (not by a remote invitation), opened a pairing window, or had a member connection
  come up. Elsewhere, in a café or a hotel, it only browses, so that its host label and the
  group tag do not follow a laptop around and its port answers nobody there. A network is
  told by the IPv4 networks of the interface (its IPv6 networks when it has none, since ISPs
  change IPv6 prefixes) and the link-layer address of its default gateway, read from the
  system's ARP table (`member/src/networks.rs`), so the same `192.168.1.0/24` behind a café's router
  is another network. Just after a link comes up, before the gateway's address is in the
  table, the addresses alone count. `networks.json` in the state directory keeps a random key
  and, for at most 64 networks, an HMAC of each under that key, which says nothing about
  them. A member that has no list yet takes the networks it is on as known, as it is most likely on the local network then. In a network it does not
  know it still finds the members that publish themselves, and once a connection to one
  comes up there the network is known. `cbb status` names the interfaces where it keeps
  quiet; `sudo cbb network` takes the current networks as known, for a network with a new
  router where every member keeps quiet. A pairing window takes connections on any network
  while it is open. A small device, which stays on the local network, takes the networks it is on as known
  at its first start in a group. A phone's member keeps no list.
- **The interface list.** A router or a gateway is on the internet side and the LAN side
  at once, and its internet side may even carry a private address (double NAT). So the
  service can be limited to some interfaces by name (`CBB_INTERFACES`, which the router's
  init script sets to the devices of its LAN zones): mDNS joins, publishes and browses only
  there, those networks alone can become known, and the member port takes a connection only when it came to an address of such
  an interface from an address on that interface's own networks (a link-local one must name
  it as its zone). The firewall should keep the internet side out as well; this holds even
  when it is opened there by mistake. Without the list every interface counts, as on a
  computer.

### Sync model

What the members must do to converge is in [protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 5; this is the
idea behind it.

- **A copy.** A clipboard change on a member becomes a copy: a random ID, the origin device,
  a hybrid timestamp, the content (a text, or images and files), its kind (ordinary or secret)
  and its lifetime, sealed to the devices of the group that read copies and signed by the
  origin ([format of 0.6](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/format.md), section 10). Its age travels beside it, outside the signature,
  since it grows on the way.
- **Passing copies on.** A member passes each copy it has not seen once to every other
  connection, also one it cannot read and also with its sync off, and drops a copy it has seen
  (it remembers the last 4096 IDs). When a connection opens, each side sends its current copy,
  so two members that meet after a copy converge at once.
- **Automatic reports and deliberate actions.** A clipboard watcher (a desktop connector or
  the Mac's pasteboard agent) reports changes; a report of the text the clipboard already
  holds, for example offered again by a clipboard manager, makes no copy. Deliberate actions
  (sending from a phone, `cbb copy`, tmux) always make a copy, and the text also goes to the
  member's own clipboard. A muted member makes no copy at all.
- **Order and clocks.** Copies are ordered by their hybrid timestamp. No member refuses a time
  that is merely behind, since members would disagree about where to draw the line and the
  group could split; a reader with a clock refuses a copy signed more than five minutes (at
  most a quarter of its lifetime) ahead of it, and counts a copy's age from its signed time as
  well as from its age, so a copy held back and sent again later is as old as it really is.
  Each hello carries the sender's wall clock, and `cbb status` warns when a connected peer's
  clock differs by more than 5 seconds.
- **Age.** The receiver turns a copy's age into a local time, so an old copy that arrives late,
  for example after a reconnect, never looks recent. Local durations are measured on a clock
  that counts the time the machine slept and does not jump when the wall clock is set
  (`CLOCK_BOOTTIME` on Linux, `CLOCK_MONOTONIC` on macOS); the hybrid clock never measures
  durations.
- **Secrets** never become the current copy that a member sends when a connection opens, are
  usable only within their own lifetime (60 seconds by default), and are written at most once:
  a reader remembers the secrets it has seen (`marks.cbor`, saved before it writes) and never
  writes one again. A reader never writes a secret's text to disk.
- **Group state and each member's own clipboard are separate.** The group's current copy is
  the latest one, so all members converge whatever happens to the connections. What goes into
  a member's own clipboard is a local decision:
  - on a device that always listens, a copy that becomes the group's current one is written
    while sync is on and the copy lives (its own lifetime, D-129; D-128): its own clipboard
    always equals the group's buffer. A copy made before the current one never becomes
    current, so it changes nothing; a member back from offline whose live copy was made after
    the current one makes it current, and every member writes it;
  - a phone, which listens only sometimes, follows "The one button" above: a gesture swaps
    its own clipboard and the group's buffer, and while its app is on screen it works as a
    device that always listens;
  - a copy from a device the group removed is dropped, also when it has not been written yet.

  Writes carry a sequence number, so they are applied in order. On a member without a
  desktop, the service keeps this own clipboard text itself, and `cbb paste`, tmux and the
  console helper use it.
- **No echo.** A member does not report a text it wrote into its clipboard as a new copy,
  even when the clipboard reports it up to 10 seconds late.

### Sync on and off

Every device has one switch, **sync**, on by default (D-55):

- **On**: its copies go to the group, and the group's copies reach its clipboard.
- **Off**: the clipboard is the device's own, as in the operating system without CBB. The
  group's text is still at hand on request (`cbb paste`, the app's button), and deliberate
  actions (`cbb copy`, sending from a phone, a paste ordered by an admin) still work.

- The switch decides only what moves between the clipboard and the group. The member stays
  connected either way, so an admin can turn it on from afar, revocations reach it at once,
  remote paste works on it, and a hub keeps serving. Sync over the internet is a second switch
  that works only while sync is on (D-45).
- Each app shows it as the first of two icon buttons on its first screen (a house with
  signal waves, without them when off; the second, a globe, is sync over the internet). One tap
  turns it off until turned on again; holding it picks a time: 15 minutes, an hour,
  8 hours. On a computer `cbb sync off [-for 1h]` and `cbb sync on`; no rights are needed,
  since it changes only this device.
- An admin turns it on or off on any member with a signed `mode` command (`cbb sync -on
  DEVICE on|off`, the apps' device page; docs/protocol.md section 15), checked like a
  `paste` command (see "Remote paste"); that change lasts until turned again.
- A computer keeps sync off, and until when, in `sync.json` in the service's state
  directory; without the file sync is on. Every member reports it
  in its hello as the mode `shared` (on) or `own` (off), so the devices list shows it. On a
  phone it decides what the automatic paths do: Android's foreground service writes the
  group's copies to the clipboard and its accessibility service sends copies by itself only
  while sync is on; the iPhone, which has no copy watching, writes a live group copy to the
  pasteboard while the app is open and sync is on.

### Muting a device

A device that misbehaves with its clipboard (a program that rewrites it over and over, a
script in a loop) sends a copy to every other device each time and gets in everyone's way.
Its own user turns sync off ("Sync on and off"); for the whole group an admin mutes it:

- **Muted by an admin.** An admin mutes any device of the group, the root too, for a time
  up to 30 days or until unmuted (`cbb mute -on DEVICE -for 1h`, the apps' device page): a
  signed `mute` command (docs/protocol.md, section 15) tells the device to send nothing, not
  even a deliberate copy, until then. Any admin ends it with `unmute`, and the last command
  counts. The device's own user ends it only where the device is itself an admin or the
  root. The device says in its hello that it is muted and until when, so every devices list
  shows it.

An admin computer mutes or unmutes itself on the control socket too, not only on the admin
socket, for the user at its screen (root and the service's own user too): it changes nothing
for the rest of the group, so the Mac app and the tray app do it without asking anything. The
user must surely be at the screen: logind says so on Linux, the console's owner on a Mac, an
active session on Windows; where nothing tells, it takes a confirmation. A mute that another
admin set is not the device's own matter, to end or to set again: it takes a confirmation, as
does muting or unmuting any other device ("Confirming admin actions"). `mute.json` keeps which
device's admin set the mute, and muting again keeps it; one without it counts as another
admin's.

The mute lasts across restarts (`mute.json` in the state directory) and ends by itself when
its time has passed. A muted device makes no copies, so nothing needs to be dropped on the
way.

### Confirming admin actions

What changes the group goes to the admin socket, which only root reaches (D-62). So that the
apps need not run `cbb` as the administrator, with the system asking for the password on
every action, the user at the screen confirms an admin action with the system's own
prompt, and the service checks that confirmation itself, never what the caller says
(`member/src/confirm.rs`, D-97). Actions come in three tiers:

- **This device itself** (muting or unmuting it, its own sync): no prompt.
- **The group's everyday changes** (removing or renaming a device, freezing an admin, muting
  another device, sending remote pastes, the quick actions, updates): one confirmation lasts
  30 seconds, on computers and phones alike. None of them lets a device in, sends copies anywhere new or lets anything type
  on this computer.
- **What cannot be undone, changes who holds the group, or lets another device in for good**
  (making a group, leaving it, recovering its root, making a device an admin, whether the group requires attestation;
  admitting a device, by its code or
  an invitation, joining a group, a hub and sync over the internet; taking remote pastes, and
  pairing a Bluetooth keyboard or a TV's remote): a confirmation each time.
  The service lists the everyday operations by name (`confirm::KEPT`); any other is
  confirmed each time.

Each prompt says what it confirms: its text, then the action as `cbb` writes it, with its
device and every other field of the request that decides what it does (`cbb remove "Laptop"`),
whole: a character that would hide shows as its code, and a request naming something longer
than 64 bytes is refused rather than shown cut. So a prompt a program raised does not pass for
the one the user expects. A user has one prompt at a time, and after a cancelled one the next waits 5
seconds, doubling up to five minutes; on Windows at most six challenges a minute. The service
logs every confirmed action with its user.

Who shows the prompt differs. On Linux polkit's agent shows it, with the action the service
names, and the service paces it. On Windows the service itself shows the action in the user's
session (`WTSSendMessage`) before it gives the challenge, and paces the challenges; the
Windows Hello key then signs that action and the SHA-256 of the request's payload, which the
service derives from the request again, so a signature confirms no other request. On a Mac each operation confirmed each time
has a right of its own (`tools.cbb.admin.each.make_admin` and so on), whose prompt, naming the
action, the installer wrote as root, and the service checks the right of the operation it
takes. Such a right is never shared with the user's session and stays good for ten seconds only in the
authorization that asked for it, long enough for the service's check, so the next request asks again;
the everyday changes share a right whose prompt `cbb` completes with the action, and a
program of the user may raise that prompt with a text of its own. Internet, the
system's prompt and the user's fingerprint, face or password are what confirm, never the text.

`cbb` run as a user of the service's group sends an admin request on the control socket when
the admin socket is out of reach, and the service takes it once confirmed:

- **macOS**: rights in the authorization database, `tools.cbb.admin` (shared in the session
  for 30 seconds), and each time `tools.cbb.admin.each` (an operation not listed) and one
  `tools.cbb.admin.each.OPERATION` for each operation confirmed each time, all for an
  administrator of the Mac, which the installer writes as root (`cbb confirm-setup`; the
  service, as `_cbb`, cannot), and the uninstaller removes. `cbb` asks for the operation's
  right, with the action in the prompt (`kAuthorizationEnvironmentPrompt`) only for the shared
  ones, so macOS shows its window with Touch ID, and sends the
  authorization's external form in the request's `auth`; the service checks that it holds the
  right, without a prompt of its own, and refuses a right that is not in the database, which
  the system's default rule would otherwise decide.
- **Linux**: two polkit actions of the same names, both `auth_admin`, so polkit asks each
  time, for the active session only, which the installer writes to `/usr/share/polkit-1/actions`
  (`cbb confirm-setup`), owned by the service's user (`org.freedesktop.policykit.owner`), so
  that polkit answers the service about another user's process. A service running as root
  writes them itself at start; one that is not root never tries, and logs at start when they
  are not set up for its user. The service runs `pkcheck`
  for the calling process: its ID and user from the kernel, and the start time `cbb` sends in
  `auth`, which polkit checks against the process itself; a start time after the connection
  came is refused, so a process that took the ID of one that connected and left is never asked
  about, and the service reads nothing of other users' processes (its unit hides them). The
  action goes to polkit's dialog as the detail `cbb_action`; polkit's agent asks in the user's
  session, with the fingerprint where it is set up. The service keeps an everyday change's
  confirmation for that user for 30 seconds itself.
- **Windows**: Windows Hello. `cbb` makes the user's Windows Hello key once and registers its
  public key with the service as the administrator, through the UAC prompt
  (`confirm-keys.json` in the state folder, by the user's SID). For each confirmation the
  service shows the action in the user's session with OK and Cancel (Windows Hello's prompt
  cannot say it), then gives a challenge on the control socket (`confirm`), bound to that
  action; `cbb` signs it with the key, which shows Windows Hello's prompt, and the service
  checks the signature, for the same action, for the user
  at the other end, in an active session; it remembers that user's 30 seconds itself. Only
  a member of the PC's Administrators group registers a key, and at every confirmation the
  service checks that the user still is one: a user taken out of it loses the key. The key is
  an RSA key of 2048 bits or more; `cbb confirm-key -remove SID` removes one.

Where nothing confirms (no polkit, a session without an agent, an SSH login, a user who may
not), `cbb` exits with 77 and the apps run it as the administrator; a cancelled
prompt exits with 75 and the apps say nothing. What needs root itself still does: installing
an update, and joining a group, where `cbb` writes the service's files. Any program of the
user may start a confirmation, but only the system's prompt passes it, and within the 30
seconds only the everyday changes go through without one. The phones do the same with their
own keys, for the same 30 seconds: on the iPhone one Face ID, on Android the app's own prompt
(fingerprint, face or PIN), never the screen unlock alone and never on a locked phone, on
HarmonyOS the system's prompt and on Aurora OS the admin PIN; the group's root key on Android
asks at each signature. An Android admin key made before 0.6.4 keeps the five minutes the
Keystore was given when it was made.

### Images and files

Images, files and folders travel wherever the platform lets a program read and write them,
with the same protection as text; formatted text (HTML next to the plain text) travels the
same way (D-56). A copy carries only their manifest, so large content never sits in every
hello and queue; the bytes travel apart, on request.

#### Where

| Device | Images | Files and folders | HTML |
|---|---|---|---|
| Linux, Wayland (data-control) | `image/gif`, `image/png`, `image/jpeg`; a GIF also as a PNG of its first frame | `text/uri-list`, `x-special/gnome-copied-files`, KDE's types | `text/html` |
| Linux, X11 and GNOME through XWayland | the same targets, large ones in INCR pieces | the same | the same |
| Linux without a desktop | `cbb copy FILE...`, `cbb paste -o DIR` | the same | no |
| Windows | `CF_DIBV5` and the registered `PNG` and `GIF` formats | `CF_HDROP` with the paths of the received copies; no virtual files (Outlook attachments, ZIP contents) | `HTML Format` |
| Mac | `com.compuserve.gif`, `public.png`, `public.jpeg`, `public.tiff` (sent as PNG) | `public.file-url` items | `public.html` |
| iPhone app | on the button and while the app runs, written to this phone only; HEIC is sent as JPEG (PNG with transparency) | Share sends images and files (up to 50 MB, the share extension's memory); the button saves received files in the app's folder in Files | no |
| Android app | reads a `content://` image with the clipboard, writes one through its FileProvider; other formats are sent as PNG | Android file managers have no system copy, so files come through the share sheet; the button saves received files in Downloads, in a folder "CBB" | no |
| ESP32, ZX Next | no | no | no |

Text-only devices take the copy, so the group converges, but never fetch its content and
keep their last text; a copy that carries text next to its image (a browser copies both)
gives them that text. Secrets and remote paste stay text only. Cut in a file manager counts
as copy: nothing is ever deleted on the source.

Images travel as PNG (screenshots) or JPEG (photos, which would grow about five times as
PNG); the sender converts HEIC and TIFF, and a receiver converts JPEG to PNG when an
application asks for PNG. A copied folder keeps its tree, up to 10 000 entries. A receiver
that decodes an image for its clipboard (Windows and the Mac, the Mac app, the Aurora and
HarmonyOS apps) reads its size from the header first and decodes none past about 48
megapixels (384 MiB decoded): a small file of very many pixels stays a file.

HTML is read next to the text, never with a secret, and goes as a copy with images or files
whose text is its alternative, so the phones and the devices without HTML get the text.
Formatted text over 8 MiB, or whose text is over 256 KiB, goes as its text alone.

#### Manifest and blob

The wire format is in docs/protocol.md, section 4, and the
[format of 0.6](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/format.md), sections 10.2 and 10.3. In short:

- The copy carries a **manifest** inside its sealed content: for each part its type (or
  name and path inside a copied folder), size and SHA-256, and an optional plain-text
  alternative. It travels in copies and hellos like a text, and the sync model applies
  unchanged; duplicates (two Macs reporting one Universal Clipboard image) are recognized by
  hash once opened.
- The parts' bytes travel as one sealed **blob**, in segments of 64 KiB that each carry
  their own tag, so a member in between holds, serves and passes on a copy's bytes without
  reading them, and learns their total only to 64 KiB.
- A member that wants the content asks a connected member that holds the blob with `get`,
  first the member it got the copy from, and receives binary `chunk` frames of at most
  256 KiB, padded to a multiple of 16 KiB. It asks for 1 MiB at a time, continues from what
  it holds after a reconnect, and asks another member on `missing` or after 15 s without a
  chunk.
- A sealed blob is addressed by its hash, so any member that holds it whole serves it, a hub
  that reads no copies too. Over the internet the hub serves its clients, which never talk to
  each other: it fetches each copy of the group within its limit over the internet, whatever
  its own sync, and serves it once it is whole. Through its tunnel it serves only copies
  within that limit, so the limit caps its whole star.
- A receiver fetches in the background once the copy is the group's current one and fits
  its limit, and writes its clipboard only when every part has arrived and matches its
  hash, so a paste never gives half a file; a newer copy stops the fetch. Progress shows in
  `cbb status` and the apps' notification.
- Images and files follow sync on and off ("Sync on and off", D-55) like text: a device
  fetches by itself and offers its own only while sync is on. The hub is the one exception:
  it fetches to pass copies on, but writes its clipboard only while sync is on.
- Android fetches images by itself, as it takes texts; files wait for the button, which
  saves them in Downloads. The iPhone fetches on its button, and an image by itself while the
  app runs; its button saves files in the app's folder in Files. Both phones serve their own
  copies to the computers, at most 100 MiB a copy.

#### Storage

The member keeps sealed blobs as files in the folder `content` of its state directory,
readable only by the service, so a Pi Zero never holds a large copy in memory. It keeps the
eight newest whole blobs, which a member that reconnects may still fetch, drops what a
stopped fetch left after a day, and empties the folder when the service starts. The apps
keep theirs in their sandbox. Nothing is kept as history.

The desktop agent (`cbb-helper agent`) fetches a copy's files over the control socket and
saves them in the user's cache (`~/.cache/cbb/received`, `~/Library/Caches` on a Mac,
`%LocalAppData%` on Windows), a folder for each copy readable only by the user; it empties the
folder when it starts. A Flatpak app gets written files through the FileTransfer portal;
files a Flatpak app copies are under the document portal's `/run/user/UID/doc`, which the
host reads.

Received names are cleaned (no path separators, `..`, control characters or reserved Windows
names, at most 255 bytes); links inside folders are neither followed nor created; nothing is
made executable; on Mac and Windows received files carry the system's mark of a download
(quarantine, Mark of the Web).

#### Size limit

| Setting | Default | Range |
|---|---|---|
| Largest copy a device sends or fetches on the local network (`cbb config max-copy`, the apps' settings) | 100 MiB | 1 MiB to 1 GiB |
| The same over the internet (`max-copy-away`) | 25 MiB | 1 MiB to the local network limit |
| Text | 1 MiB | fixed |

The receiver's limit decides (D-57): a sender offers any copy within its own limit, each
receiver fetches only what fits its own and says once that a copy was too large ("A 300 MB
copy from Mac is over this device's limit of 100 MB"). The hub's internet limit
(`max-copy-away`) caps its whole star. The limit protects the memory and disks of small
devices, mobile data, the hub and the forwarder's 2 MiB a second per group; beyond 1 GiB
Connect Beyond Borders is the wrong tool.

#### Protection of images and files

A copy's images and files are sealed end to end like its text (D-84): only the devices it
was sealed to open the blob, and the origin's signature covers the blob's hash, so neither a
member serving from its cache nor a hub can read or change it. Around that, the rules of
"Sync over the internet" hold unchanged (D-58): on the local network chunks travel inside the member
connection's mutual TLS 1.3, over the internet only inside the group's WireGuard tunnel with
member TLS inside it, so the forwarder and the blind relay see neither the blob nor headers
nor inner addresses. What stays visible: the network between a client and the hub sees that
roughly so many megabytes went; padding chunk frames to 16 KiB and cover traffic cannot hide
a large transfer.

### Sync over the internet

Over the internet, and between subnets that mDNS does not reach (for example a Pi on
192.168.20.x and the rest of the group on 192.168.0.x), members reach each other through the
group's own WireGuard tunnel in a star around one member, the hub. `cbb` runs the tunnel
in-process (GotaTun with its own network stack, `member/src/hub.rs` and `member/src/awg.rs`),
as the phone apps do through `ffi/`; the member protocol exchanges its keys, and `cbb global`
turns it on with the consent below and makes a computer the hub. The phones are clients
only. Remote invitations, the forwarder (`cbb forward`), the blind relay (`cbb relay`),
several hubs and moving the hub are described below.

#### Turning it on, step by step

Every widening of what the group exposes is the user's own choice, made in turn:

1. **The local network only**, the default. A new group, and every device that joins it,
   syncs on the local network and has no tunnel key; nothing listens or connects beyond the local network.
2. **Sync over the internet**, turned on by the user: on a computer, which its Hub setting
   then makes one of the group's hubs, and on each device that should sync
   over the internet (`cbb` on a computer, a switch in the app). Only then does the device make
   its tunnel key and offer it to the hub. The screen that turns it on says what changes: the
   hub's port is reachable from the internet, only through WireGuard with the group's keys.
   Until then the service reaches only the local network (loopback, private IPv4,
   link-local, multicast, unique-local IPv6), and only the local network reaches its member
   port. Every computer enforces it in the program: the member port drops other addresses,
   and the service dials no address over the internet (`member/src/discovery.rs`). With sync over the internet on, the service may reach beyond the local network only the group's own servers, from the group's settings: its hub, forwarder and
   relay, self-hosted or not, and nothing else on the internet (D-61). A client's WireGuard
   socket sends only there too. Linux and Windows add a second line of defence outside the
   program: on Linux the systemd unit (`IPAddressDeny`/`IPAddressAllow`), on Windows the
   outbound block rule `cbb-home-only` of Windows Firewall for the service and
   inbound rules for the local subnet. `cbb global on`, `hub`, `relay` and `cbb pair
   -invite`, with `sudo` or as administrator, add exactly the group's servers to that limit
   (a drop-in with their addresses, or the rule without them), `cbb global off` takes them
   away, and `cbb global allow` follows the servers when the hub's addresses change, which
   the client learns without root: `cbb global` and `cbb status` say when the system's limit
   lags behind. One exception: a hub reached at its own address answers its clients wherever
   they are, but only those that prove the group's keys. Windows opens only the hub's UDP port
   for that; systemd cannot allow one port only, so on Linux such a hub's unit allows every
   address and the program's limit holds alone. A Mac has the program's limit only, since
   macOS limits a single program's network only through a Network Extension of a signed app
   (item 22 of [roadmap.md](roadmap.md)).
3. **A device whose keys sit in a file**: on a computer without a TPM or a Secure Enclave
   (see "Device keys in hardware") the consent says more. It explains that whoever copies the
   files (root on that device, its disk or memory card, an unencrypted backup) can act as
   the device from anywhere until it is removed, and gives the measures: encrypt the disk
   (LUKS, BitLocker, FileVault), keep the state directory out of unencrypted backups, and
   remove the device at once when it is lost or its root may be taken. `cbb devices` shows
   where each device keeps its keys. The tunnel keys exist from the device's start, so that it
   learns its hubs on the local network with the switch off (D-150): what the consent warns of holds from
   then on, and the switch only decides whether the device itself goes through a hub.
4. **Remote invitations**, possible only once sync over the internet is on at the hub.

Each step can be turned off again. Sync over the internet, off from the start or turned off,
keeps its keys and the hubs' offers, so that the device still learns its hubs on the local network and reaches them as soon as
it is turned on again; it only goes through no hub. The documentation and the apps
explain each step where it is turned on, in the same words.

#### Rules

These take precedence over convenience:

1. The safety of clipboard data over the internet comes first. A feature that cannot
   keep the data fully protected is not built.
2. No third-party services for the clipboard: no Tailscale or other overlay network, no
   cloud. WireGuard of our own, inside our own programs. The project's own forwarder, blind
   relay and push service carry only sealed packets and wake-ups (D-74), and a user can run
   each of them on a server of their own.
3. A star. Over the internet a client talks only to the hub, never to another client, and the
   hub decides what reaches whom.
4. On the internet, data exists only inside the tunnel, with the member protocol's mutual TLS
   inside it: nobody but the group's devices reads the contents, the inner headers or the
   inner addresses.
5. The tunnel serves Connect Beyond Borders only and cannot be used as a general VPN.
6. Where WireGuard is blocked, the user can switch on VLESS.
7. Groups are fully isolated from each other on the project's forwarder and cannot affect
   each other, even from one network.

What no design hides, and the documentation says so: the network between a client and the
hub (or the forwarder) sees that encrypted packets go to that address, when, and roughly how
many. VLESS makes them look like an ordinary HTTPS connection to a website: the
forwarder's own site. Where a network admits only listed addresses (allow-lists), no protocol helps.

#### The hub

- One member of the group, a computer of the user's on the local network, is the hub. It need not stay
  on: while it is off, nothing syncs over the internet, and the devices on the local network still sync
  among themselves. The user chooses: a computer that is always on, one that is turned on
  when sync over the internet is needed (for example to copy codes from afar for an hour), or
  no hub and sync on the local network only. `cbb global hub` and the documentation say so. Any
  computer can be the hub: Linux, FreeBSD, a router, a Raspberry Pi, Windows or a Mac. A
  phone is never the hub, not even the root's (D-134): it is not always on, cannot accept
  connections in the background, and nobody reaches it from afar. A group with no computer
  meets at a blind relay (below).
- Why sync over the internet needs a computer of the user's: the hub must be on and
  reachable all the time, it must be on the local network so that the devices hand it their keys there
  (below), and it is a member of the group, so it must be the user's own device. Copies are
  sealed end to end (D-84), so it need not read them: the user makes it a trusted hub, an
  admin that reads copies like any reader, or one that only passes copies on, which reads
  none and needs no keys in hardware (docs/protocol.md, section 11); an
  always-on board such as a Raspberry Pi without a TPM can be the latter. Any other meeting point is someone else's server, which learns at least which
  devices talk and when; the user's own hub lets nothing out but encrypted packets. A group
  without such a computer syncs on the local network only, unless the user runs a blind relay of their
  own (below).
- Changing the hub means making another device the hub, for example when the old one
  breaks. The new hub starts with no keys and learns each device's key when that device next
  connects once to its local network; a device that stays over the internet meanwhile cannot reach it until it returns to the local network.
  A new address, provider or forwarder is not a change of hub: the hub keeps its key and
  tells its clients the new address.
- The hub runs WireGuard in user space inside `cbb` (GotaTun, which speaks plain WireGuard
  until the group switches AmneziaWG's obfuscation on, with smoltcp as its in-process
  network stack), as do the clients. The operating system sees only encrypted UDP on one
  port: there is no `wg0` interface, no route, no IP forwarding and no firewall rule to get
  wrong.
- Behind the tunnel the hub's stack has one open port, the member protocol's. There is no
  internet, no local network and no other client behind it, so the tunnel cannot carry
  anything else.
- Each client has exactly one tunnel address, a unique-local IPv6 address derived from its
  device ID, and the hub drops packets from any other source address (WireGuard's cryptokey
  routing). A client's tunnel admits only the hub's address. Nothing forwards packets between
  peers; the hub passes clipboard events at the member protocol level, as every member
  already forwards events to its peers.
- Inside the tunnel the member protocol runs unchanged, with mutual TLS 1.3 by the member
  keys the records name: a valid WireGuard key alone gets no further than the TLS handshake.
- Each client has its own WireGuard preshared key, random and handed over on the local network, so that
  traffic recorded today stays protected against a future quantum computer (WireGuard alone
  is not post-quantum secure).
- Fail closed: over the internet a member talks to the group only through the tunnel. If the
  tunnel cannot be built, nothing is sent, and the app or `cbb status` says why, with the
  real cause in debug builds.

#### Groups without a computer

Everyone in a group has a phone; not everyone has a computer. A group made on a phone with
TVs, set-top boxes, other phones or small devices and no computer has no hub, and phones and
the Android app on a TV only dial (D-134).

- **On the local network** the devices sync wherever one listens: a small device (`cbb` on a board or a
  router) accepts connections as every member does, and can be the group's hub.
- **At a blind relay.** The group's root sets a relay, the project's or the user's own
  (`cbb relay`, below), and every device meets the others there while its app or service
  runs, on the local network and from afar. The relay passes sealed packets and learns only which devices
  talk and when.
- **Making a computer the hub.** When a computer that can be the hub joins (Linux, FreeBSD,
  Windows, a Mac, a board or a router), above all one that is always on, an admin phone
  offers "Make it a hub" on its page (docs/apps.md, "Screens"): sync over the internet then
  works with every app closed. A computer that is no admin yet is made one first, on the
  root phone, or marked as a hub that only passes copies on (`cbb global hub
  -forward-only`, which only the root signs).

##### Groups without a working hub

| Situation | What happens |
|---|---|
| Phones only, or phones and Android TVs or other Android devices | they meet at the group's blind relay while they run (Android in its foreground service, an iPhone with its app open) |
| A phone and small devices | syncs on the local network, where small devices listen; a small device can be the hub, else the blind relay from afar |
| A computer is the hub but is off, broken or offline | another hub of the group serves: the root's computer and every admin computer with a hub set up (D-96; docs/protocol.md, section 11); the root can order the main hubs in a signed table (D-65, `cbb global hubs`) |
| The hub's home has no public address and the project's forwarder is not reached | nothing syncs over the internet, unless the group has a forwarder or relay of the user's own (`cbb forward`, `cbb relay`) |
| A network blocks WireGuard | AmneziaWG, then VLESS; the hub's setting in every app |

##### What runs on a phone

The Live member is the phone's client (D-122): the guest tunnel of a remote invitation,
sync over the internet through a computer hub's tunnel, the link to the group's blind relay and
remote invitations an admin phone makes through a hub of the group. It refuses a hub
command, and the records make no phone a hub (D-134).

#### Reaching the hub

- A client tries the hub's addresses in order: its public IPv6 address directly, then a
  public IPv4 address (a forwarded port), then the project's forwarder. A client needs only
  outgoing connections and opens nothing.
- The hub needs one inbound UDP port for direct access, which the user forwards on the
  router (the guide says how); without it the hub is reached through the forwarder.
- A client's own address changes need nothing: WireGuard follows a client to its new address
  with its next authenticated packet. When the hub's address changes (a new IPv6 prefix), the
  hub tells its connected clients through the tunnel and updates its registration on the
  forwarder; a client that was offline comes in through the forwarder, learns the new
  address inside the tunnel and moves to the direct path. No DNS name is needed.
- WireGuard's persistent keepalive of 25 s keeps NAT mappings open.

#### The forwarder

For homes behind carrier-grade NAT, and for clients without IPv6, the project runs a
forwarder on its own server for all users. It holds no keys and only passes encrypted
WireGuard packets between a group's clients and that group's hub (`cbb forward`,
`cbb global hub -forwarder`; the wire format is in [protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 13).
The project's forwarder runs at `cbb.tools`; a user can also run `cbb forward` on a server of
their own ([self-hosting](admin/self-hosting.md)).

- **One port for all groups, routed by `mac1`.** Every WireGuard handshake initiation
  carries `mac1`, a MAC keyed with the responder's public key. The forwarder knows each hub's
  public key from its registration, so it finds the group by checking `mac1` against the
  registered keys; it still holds no key that decrypts anything. Nothing is added to the
  packets, and `mac1` looks random to anyone who does not know the hub's public key, so the
  network cannot tell groups apart. Data packets then carry the receiver index the hub chose
  in the handshake, which the forwarder maps to the group together with the client's address.
  The check costs one BLAKE2s per registered group per handshake (a client's handshake comes
  every two minutes while it is active), tens of milliseconds for 100 000 groups; beyond that,
  groups are spread over several servers. AmneziaWG's header protection hides `mac1`, so an
  obfuscated hub gives the forwarder its group's settings when it registers ("Blocked
  networks"); the forwarder then tries them only on handshakes of the size that group's
  have, and on the packets of addresses that already have a session with it. In VLESS mode
  the forwarder lets in only the VLESS user IDs of registered groups and routes what comes
  inside the same way. Each group's packets come on an XHTTP path of its own, which the
  forwarder derives from its key and the group and gives the hub when it registers; the
  path built into the programs serves only a hub's registration, which a hub on a network
  that lets only HTTPS through makes inside VLESS too. Those built-in ways in are backed by
  a signed list, `entries.json`, that the project renews beside `keys.json` and every member
  passes on, so a blocked way in is replaced without a release ([protocol.md](protocol.md),
  section 16, "Entry points").
- Clients behind one shared address are told apart by address and port, as the hub's own
  WireGuard does. A packet is passed only to its own group's hub; there is no shared path
  between groups.
- **Registration.** The hub keeps one connection out to the forwarder and registers its
  WireGuard public key with the period's hubs' credential (D-67, D-75,
  [protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 18). The group lives in periods of 35 days, a new one about every three weeks: for
  each, the root signs inside the group a fresh tag for the servers and a fresh period key,
  and every device signs with its member key a fresh server key, which is all it shows the
  servers. The period key signs the hubs' credential: the hashes of the hubs' and the admins'
  server keys, padded, with a version and an expiry. The hub's TLS shows only a certificate
  of its server key, which names neither a device nor a group. The forwarder takes the first
  period key it sees for a tag and from then on only that one, and a hub its newest
  credential lists, so a member that is no hub cannot take the hub's place; a removed device
  knows a period's tag, so its removal starts a new period. Its state is the open connections
  and, on disk, under a keyed hash of each period's tag, the version of the newest
  credential and a hash of the period key, so an older credential is refused even after a
  restart. The forwarder reads the format with a reader of its own (`internal/blind`); a hub
  (`member/src/forward.rs`) registers once the credential lists its server key, and shows
  that credential alone (`cbb-forward/3`, D-106).
- **No interference.** Limits per group: packets and bytes per second, at most 16 clients,
  memory. A group that reaches a limit is slowed down alone. Limits per source: registrations
  per address, per network (/24, /64), per wide network (/16, /48) and per IPv6 provider
  (/32), and a share of the
  budget for checking handshakes against the groups per network, so a few hosts can neither
  fill the forwarder nor starve the others. Every limit of the forwarder and the open relay,
  who pays for it and what a genuine group keeps are in [the servers' budget](relay-budget.md).
- **Nothing to gain.** Whoever takes the forwarder over sees the same encrypted packets as
  the network and can at most stop forwarding.
- It learns the hub's WireGuard public key, the addresses of the hub and its clients, and the
  timing and sizes of packets: any forwarder has to know which hub a client's packets go to.
  From a registration with a credential it also learns the period's tag, the hub's server
  key, the credential's key hashes, padded, its version, expiry and period key, none of which
  outlives the period (D-67, D-75). It also
  learns the group's obfuscation settings and, with VLESS, the group's VLESS user ID; and from the
  number of clients that send packets, roughly how many devices that connect over the internet. It does
  not learn the texts, the devices' names, or which client address is which device. This
  metadata is accepted by design: it reveals that a group
  exists and how busy it is, never what it syncs, and hiding it would need a chain of relays. It logs none of it; what it knows lives in memory while the
  connections last, but for the credentials' versions above. The clients' addresses cannot be hidden from it, since they are where its
  answers go; a chain of relays in the manner of Tor would hide them at a cost in speed and
  complexity that the project does not take on.
- The hub changes its WireGuard key for its clients with each period of the server
  credentials, about every three weeks, handing the next key to its clients inside the tunnel three
  days ahead, so that the forwarder cannot link a group's traffic from one period to the
  next by the hub's key ([protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 11, "The hub's key").
- The forwarder is a program apart, `cbb-forward`, which holds no keys and runs under a user
  of its own; `cbb forward` starts it. A hub never runs on a rented server: that would put
  the decrypted clipboard on someone else's hardware.

#### Keys and pairing

- Each device creates its own WireGuard key pair when sync over the internet is turned on
  there, not before; the private key never leaves it and never appears in a QR code.
- A device gets the hub's public key and addresses, the forwarder's address and port, and
  its preshared key inside the member TLS, on the local network, when it joins or later on request; its
  public key reaches the hub the same way, in message `tunnel`. The hub admits a key only from
  a member connection, for the device whose member key the records name on that connection,
  so the connection binds the key and no extra signed record is needed (one would ask the
  root phone for Face ID for every device and add nothing the connection does not prove).
  The wire format is in [protocol.md](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 11.
- Removing a device (its removal record) makes the hub drop its key at once. A new
  preshared key can be issued through the tunnel at any time.
- A device joins with the six-digit code only where no stranger can try it: on the local network, or through a path the user already controls (see "Joining from another
  network"). The code is short, so the open internet never reaches that pairing: there
  anyone could try it, and before it joins a device has neither a record nor a tunnel. The usual order is: the device joins on the local network, meets the hub there and hands it
  its key, and from then on syncs from anywhere. Keys and preshared keys can be renewed
  later through the tunnel, since the member TLS runs inside it.

#### Joining from another network

Three ways admit a device that is not on the local network. The first two work for the
pairing itself; the third, the remote invitation, works for computers, phones and small
devices alike.

- **Through SSH.** When the new computer can log in to a computer of the group that admits devices,
  it forwards a local port to the member port, `ssh -N -L 18764:localhost:8764 user@member`;
  the user runs `cbb pair` on the member (in another SSH session) and
  `cbb pair -code 127.0.0.1:18764` on the new computer. The member sees a connection from
  itself (loopback), which it accepts, and the usual pairing (CPace with the code inside
  TLS) runs inside SSH. A remote desktop (RDP, VNC) gives a screen, not a network path; it
  still needs the SSH forward or a VPN.
- **Through a VPN of the user's own** that gives both devices private addresses (RFC 1918
  IPv4 or IPv6 unique-local), such as a WireGuard the user runs: the member port accepts
  private addresses, so `cbb pair -code <member's VPN address>:8764` works. Addresses
  outside those ranges, such as the 100.64.0.0/10 of carrier-grade NAT that some overlay
  VPNs use, are refused like any address of the internet. On Linux the installer's
  firewall rules allow the private networks the machine had when it ran, so after setting
  up the VPN the installer is run again. Only a VPN the user runs fits the rules above: the
  member port is then open to every peer of that VPN.
- In both ways the device joins, but members find each other by mDNS, which crosses
  neither SSH nor a VPN, so it would meet the hub only on the local network. So after a join by address
  the new member keeps dialing that address as a member while the SSH forward or the VPN
  is up and discovery does not find the member: it syncs at once, and a device that joined
  through the hub hands it its tunnel key as soon as sync over the internet is on there, and
  syncs over the internet from then on. It stops once it holds the hub's offer; the address is
  not kept across a restart of the service.
- **Remote invitation**, for a device that shares no network and no SSH with the
  group. An admin makes it: the root or an admin phone, or the root or an admin computer
  (`cbb invite`, or Send an invitation in the Mac app and the tray app, which run `cbb invite
  -app` as the administrator). One button makes it, on the hub itself or through a hub of the
  group the admin is connected to (docs/protocol.md, section 12). It is shown as a QR code,
  the usual way; its text or its file (`.cbbinvite`) is the fallback for a computer and for a
  channel that carries no picture. It is never typed. On a phone, Start's Join with an
  invitation scans it, and the invitation waits on its own screen to be accepted or
  declined; on a computer, `cbb pair -invite` takes the file or the text. The invitation
  (`cbb://join#...`) names no hub and no group: it holds a one-time ID and a 256-bit secret,
  a guest path with the hub's key and addresses (and the forwarder's, with its way over VLESS
  for networks that let no UDP through), a one-time WireGuard key pair with its preshared key
  for a guest tunnel and the obfuscation settings, and the rights it gives; it names no kind of
  device, so any device joins by it as a plain member (D-148). It serves one device once, for at most a day (an hour by default), and
  the admin can cancel it.
  - An admin that is not the hub hands the guest key to the hub inside member TLS before
    the invitation is used, and keeps the pairing; the hub passes the guest's pairing bytes
    to it. The hub adds the guest key as a peer that reaches only the pairing service at the
    hub's guest address `fd00:cbc::1` inside the tunnel, never the members' sync, and drops it
    after one use, at expiry, or after three failed attempts. A packet without that key gets
    no answer, as for any unknown WireGuard key.
  - The new device opens the guest tunnel and pairs with CPace on the secret, the same
    exchange as on the local network. The admin who made the invitation then sees the device's name,
    system and key fingerprint; nothing is admitted until the admin confirms (Face ID on a
    phone, a question in the terminal for `cbb invite`), and only then is its record written.
  - Once admitted, the device offers its own tunnel key through the guest tunnel; the hub
    admits it, drops the guest peer, and the device reconnects with its own key as an
    ordinary client. The guest stays for a day after the admission until then, and the device
    keeps the invitation and tries again, so a device that starts late or loses its network
    right after the join still gets through.
  - Why it is safe over the internet: without the guest key nobody reaches the hub at all;
    the 256-bit secret makes guessing hopeless and CPace allows no offline attack; the
    guest reaches nothing but the pairing; and the admin's confirmation names the device,
    so an invitation stolen and used first is seen and refused. The invitation is a secret
    until it is used, so the user passes it only through a channel they trust; the app says
    so when it shows it.

#### Groups that sync on the local network only

On the local network no hub is needed: the members sync directly, with the phone as
the root and any computers and small devices. Some member has to accept connections: a Linux
member, a Windows PC, a Mac or a small device; only phones never do. So any group with a
computer or a small device besides its phones syncs on the local network.

#### Blind relay

For a group with no computer that could be the hub, a blind relay can stand in as the
meeting point (D-68). It holds none of the group's keys, ends the clients' WireGuard tunnels,
and joins the member TLS of two clients of one group end to end, so it reads nothing. It is
still a star: clients reach only the relay, and the relay decides which two connections to
join. What it learns, and what the user's own hub would not let out: which devices of the
group are online and their addresses, which of them talk, when, and how much. Both devices
must be online at once, since it stores nothing.

Anyone who needs it may use it: the project runs an open relay at `cbb.tools`, and a user may
run their own just as easily (`cbb relay`, the [guide](admin/self-hosting.md)). A device
meets at a relay only after the user agrees to what it learns: `cbb global relay` shows it
and asks, and the phone apps say it before their switch. The relay keeps nothing about
the devices in its logs, but a user who would rather nobody saw even that runs their own
relay, or a hub.

- `cbb relay -group GROUP` runs a relay for the groups it is given (each by its root key and
  recovery key, as `cbb status -relay` prints them) and no other;
  `cbb relay -open` serves every group that registers, as the project's relay does, within
  limits that keep groups nobody vouches for from filling it (finding 3 of the security
  audit): 4096 groups, 16 registrations from one address, 64 from one network (an IPv4
  /24 or an IPv6 /64), 256 from one wide network (an IPv4 /16 or an IPv6 /48) and 1024 from
  one IPv6 provider (a /32), and 1 MiB
  a second of copying for each group, besides the limits of every relay
  ([the servers' budget](relay-budget.md)). An open relay forgets a group once its last
  device leaves.
- The group's root sets it with `cbb global relay ADDRESS -key KEY`, in place of a hub, after
  the user agrees; the key is the pin of the relay's own key, as with the forwarder. The root
  signs the relay in the group's settings (field 15, D-121), and every device takes it from
  the records and shows the relay a face of its own.
- A device registers with the certificate of its server key for the period and the period's
  credentials (D-67, D-75, protocol.md, section 18), and proves it holds a fresh WireGuard
  key. The relay then gives it a tunnel, a preshared key and a tunnel address of the relay's
  choosing, and drops it when the registration ends.
- Inside the tunnels the relay listens on one port. Each device keeps a connection there
  for notes: which of its group's devices are on the relay, and calls. The device with the
  lower pseudonym dials the other through the relay; the relay calls the other, joins the two
  connections once it answers, and copies the bytes. Member TLS then runs end to end
  between the two devices, and the answering device checks that the key is the caller's, so
  the relay cannot pose as a device.
- The relay sees which devices of a group are online, which of them talk, when and how
  much; it cannot read the clipboard or pose as a device. It knows a device only by a
  pseudonym, the hash of its server key, under the period's tag; all of it changes each
  month, and it holds no device ID or record. It refuses a
  device the members' credential does not list, and drops one a newer credential leaves out.
  A relay that serves a fixed list of groups also sees the period credential and the group's
  root key, since it knows its groups by them; an open relay never does. It speaks only
  `cbb-relay/3`.
- The wire format is in docs/protocol.md, section 14.

#### Blocked networks

1. **AmneziaWG**, WireGuard with randomised message headers, junk and imitation packets
   before the handshake and padded messages. Same keys and cryptography; a hub speaks plain
   WireGuard unless the user switches AmneziaWG on (`cbb global hub -obfuscate`, or the hub's
   setting in the apps); setting the hub again, also by another device's hub command, keeps
   what it had. `cbb` and the
   phones' tunnel always wrap GotaTun's messages in AmneziaWG (`member/src/awg.rs`); without
   settings it is plain WireGuard on the wire.
   - The hub makes the group's settings at random and keeps them for a period of the
     group's server credentials, while obfuscation stays on, then the next ones it gave its
     clients ahead of time (protocol.md, section 11): 3 to 8 junk packets of 40 to 600 bytes before each handshake, 16 to 64 random
     bytes in front of each handshake message and 16 to 32 in front of each data message,
     each message type drawn from its own random range instead of WireGuard's 1 to 4, and a
     header protection key that encrypts the rest of each header (the session indices
     among it) with the padding in front as its nonce. Nothing on the wire then starts or
     sizes like WireGuard, and no field stays the same from packet to packet, so no
     constant of the group fingerprints it either.
   - The settings travel like the rest of the hub's offer: inside member TLS on the local network
     (docs/protocol.md, section 11), and in a remote invitation. They hide what the packets
     are, not what they carry; the security is WireGuard's and the member TLS's with or
     without them, so they are not a secret the design relies on. A client that has not met
     the hub since obfuscation was switched on or off cannot reach it over the internet until
     it has.
   - The forwarder routes by WireGuard's own headers and `mac1`, which the header
     protection hides, so an obfuscated hub gives the forwarder the group's settings when it
     registers, over the registration's TLS. The forwarder takes the protection off a copy
     of each packet to read the type, the indices and `mac1`, and passes the packet on as
     it came. The settings give it nothing it did not have with plain WireGuard: the same
     headers, never a key that decrypts anything. The hub's hellos to the forwarder are
     masked with a key the forwarder gives every hub, so they show no constant either.
   - The phones keep the settings with the hub's offer and start their tunnel with them
     (`ffi/src/tunnel.rs` takes them as JSON), as `cbb` does (`member/src/awg.rs`).
2. **WireGuard inside VLESS**, between a client and the forwarder, with
   Xray-core (MPL-2.0) in the forwarder, and in the phones' and `cbb`'s
   Rust tunnel (`member/src/vless.rs`); VLESS
   carries the UDP packets itself. The forwarder then has one path for everything, the hub does not
   change, and traffic is always inside our own tunnel. VLESS adds no security of its own and
   the design does not rely on it: the boundary stays the member TLS, then WireGuard.
   - The transport is XHTTP, which the forwarder names to each registering hub:
     - **XHTTP behind the web server of its own site**, as on `cbb.tools`
       (`cbb forward -vless-xhttp cbb.tools`): the web server (nginx) ends the TLS with the
       site's own certificate on TCP 443 and passes one path to the forwarder, which listens
       only on the loopback address; every other request gets the site. The path is made at
       random and kept in the key file; it keeps scanners off the listener and is not a
       secret the design relies on. The client's TLS has Chrome's fingerprint (uTLS) and
       checks the site's certificate against the public CAs; XHTTP's `packet-up` mode is
       plain HTTP requests, which every web server and proxy passes. The web server sees the
       group's VLESS user ID and encrypted packets, nothing more, and that location keeps no
       log.
   - The hub's user switches it on per group (`cbb global hub -forwarder ... -vless`, or the
     apps' switch). The hub makes the group's VLESS user ID, the forwarder lets that ID in
     while the hub is registered and tells the hub its transport and settings, and the hub
     gives all of it to its clients with its offer, inside the member TLS on the local network.
   - VLESS comes with AmneziaWG: a hub that sets VLESS speaks AmneziaWG too. A client tries
     the hub's endpoints over UDP first, in AmneziaWG, which is faster and where UDP passes
     shows nothing the network knows, and VLESS after them; the way that worked goes first
     the next time. It never tries plain WireGuard where VLESS is set, which would show the
     network what the user wants to hide and could get the forwarder's address blocked,
     VLESS with it. Inside VLESS, AmneziaWG's junk and padding hide WireGuard's fixed sizes
     and rhythm from what the TLS records show. The hub sends no offer until it has the
     forwarder's settings, and a client that does not know the transport stays on the local network.
   - What the network still sees of XHTTP is TLS records: their sizes, their timing and how
     long a connection lives. The client reuses its HTTP connections as Xray's own client
     configuration does by default, dropping each after a random number of requests and
     seconds, spaces its uploads at random, and pads every request (Xray's padding); the
     numbers are Xray's usual ones, since a rare constant would itself be a fingerprint.
     The site's name stays visible in the TLS handshake: a network that blocks the site
     blocks the way, which a CDN in front of the site or a forwarder of the group's own on
     another site answers.
   - The forwarder passes whatever comes over VLESS to its own UDP port and routes it as it
     routes every packet, by `mac1` and the indices, so VLESS cannot be used to reach
     anything else; with AmneziaWG on as well, both apply.
   - Risks: WireGuard over TCP adds latency on a lossy network (TCP inside TCP), which a
     clipboard tolerates; XHTTP's packet-up costs a request per batch of packets.
3. **`cbb` and the phones.** AmneziaWG around GotaTun (`member/src/awg.rs`), and VLESS over
   XHTTP on Linux, a client of its own on rustls and HTTP/1.1 (`member/src/vless.rs`, its bytes
   in `cbb_core::vless`), without Chrome's TLS fingerprint: a network sees rustls's
   ClientHello and HTTP/1.1 where Xray's client shows a browser's and HTTP/2. The site's
   certificate is checked with `cbb_core::tls::web`, which adds RSA and P-384 to the members'
   provider, against the system's trust: the system's own check on Apple's systems and
   Windows (rustls-platform-verifier), which keep no CA file every app may read, and the
   system's CA files elsewhere (Linux's bundles, Android's folders). A way over VLESS that
   cannot start leaves the hub's addresses over UDP, unless it is the device's only way. REALITY, which borrows a well-known site's TLS,
   is not written in Rust (D-91): it needs a browser's ClientHello, which rustls does not
   make, and `cbb.tools` runs XHTTP.

sing-box is not used (GPL).

#### Members

| Member                         | Tunnel                                                                                        | Role                     |
|--------------------------------|-----------------------------------------------------------------------------------------------|--------------------------|
| `cbb` (Linux, FreeBSD, macOS, Windows, routers, small devices) | GotaTun's WireGuard (from Mullvad) with smoltcp's TCP, in its process; AmneziaWG and VLESS over XHTTP of its own | hub or client |
| The forwarder (`cbb-forward`, Go) | none of its own: it passes the tunnel's packets; Xray-core as a Go module for VLESS | forwarder |
| iPhone app                     | in the app process, no Network Extension; the Rust tunnel of `ffi/src/tunnel.rs` (D-87)        | client, while the app is open |
| Android app                    | in the app process, in the foreground service the app already has; no `VpnService`            | client, while the app is open or in its foreground service |
| the ESP32 firmware   | none                                                                                          | local network only                |

- On phones the tunnel is ordinary UDP traffic of the app. It does not take the phone's
  single VPN slot, the user's own VPN keeps working, and the app is not a VPN app (Apple's
  guideline 5.4 and Google Play's VpnService rules concern apps that create a device VPN).
- The phones' member in the Rust core dials the tunnel with its member TLS: the app opens a
  port on the loopback address that leads into the tunnel and hands it to the member. Another
  app that connects to that port reaches only the hub's member TLS. A phone takes a blind
  relay's calls on a member port on the loopback address too, only from the device the relay
  announced.
- `cbb` does the same: GotaTun's WireGuard over a UDP socket and smoltcp's TCP run
  in one thread of `cbb`, behind a port on the loopback address that its member TLS dials, so
  no TUN device, no root and no capability is needed. GotaTun takes its AEAD from ring, whose
  C and assembly would need a C cross compiler for each target; `cbb` gives it a
  stand-in with ring's API on RustCrypto's ChaCha20-Poly1305 (`ring-shim/`), the
  implementation its TLS uses too, so it stays all Rust and links with rust-lld. GotaTun
  speaks plain WireGuard; `cbb` wraps its messages in AmneziaWG for a hub that
  hides its tunnel (`member/src/awg.rs`) and carries them over VLESS with XHTTP when the offer
  has it (`member/src/vless.rs`).
- The tunnel runs only while the app does. A phone whose app is closed learns of a new copy
  by a sealed push, where the user turned it on (D-74; "Watches", "Delivery"), and gets the
  text when the app opens.

#### Traffic analysis

Every member frame is padded to a size of the format's grid (64, 256, 1024, 4096 or
16 384 bytes, then multiples of 16 KiB; [format of 0.6](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/format.md), section 9.1), so the network
learns a text's size only to its step, and chunk frames are padded to a multiple of 16 KiB.
There is no cover traffic: the network between a client and the hub sees when a copy goes.

#### Rejected

- Overlay networks (Tailscale, Headscale, ZeroTier): third-party services.
- A public relay that routes by the TLS server name: the name shows on the network, and it is
  a server between the user's devices.
- Hole punching: needs a coordinating server and fails on part of the networks.
- A system WireGuard on phones (the WireGuard app, or a Network Extension): takes the VPN
  slot, the app cannot tell whether it is up, and on iOS needs an organisation developer
  account.
- Copies stored on a server for members that are off: someone else's server.

#### Cost

- With a public address on the local network: nothing; the hub is a member the user already has.
- The forwarder: a small virtual server serves thousands of groups, since clipboard texts are
  small; traffic is the texts and the keepalives.
- On the devices: one UDP socket and an in-process network stack, a few megabytes of memory.

### What the servers learn

The wire format is in docs/protocol.md, section 18 (D-67, D-75). A forwarder and a relay check short credentials
made for them instead of the group's records, which name the root's and the admins' devices
with their names, systems and dates:

- **Periods.** The group lives in periods of 35 days, a new one about every three weeks. For each, the root signs inside
  the group a fresh tag for the servers and a fresh period key, and every device signs with
  its member key a fresh server key, the only key it shows the servers in that period. A
  removal or a change of root starts a new period at once, since a removed device knows the tag.
- **The hubs' credential**, signed by the period key: padded hashes of the hubs' and the
  admins' server keys. The forwarder takes the first period key it sees for a tag, then only
  that one and the newest version, so a member that is no hub cannot take the hub's place.
- **The members' credential**, for a relay: padded hashes of the members' server keys,
  signed by the period key or an admin's server key. The relay knows devices by these
  pseudonyms only, and the members map them back to devices by the server credentials.
- A device registers with a certificate of its server key alone, which names neither a
  device nor a group, and the hub gets a new WireGuard key with each period.
- What stays: the period's tag and pseudonyms (for a month), roughly how many hubs or
  members there are, addresses, timing and sizes.
- Inside the group every device keeps using the full records.
- **Push, the one exception.** A phone's push registration names the group's face toward
  the push service in the period it was made (the send key signs it), so the registration
  holds only on that group's connection. A new period would leave a phone whose app is
  closed without push until it registers again, so a member keeps the previous face's
  server key and credentials for push only: until they expire, or until no registration it
  holds names the old face, whichever is first. It uses them for nothing but sends to
  registrations that name the old face, which also wake the phone to sync and register under
  the new one; never for a registration of a device the records show removed (that
  registration is dropped at the removal); nothing else of an ended period is kept. The
  sender decides which faces it still needs (`member/src/pusher.rs`, `Sender::needs_face`);
  the member keeps the previous face in `push-previous.cbor` while it serves and makes its
  server key again from the server secret and the period's tag, so a restart keeps it too
  (`member/src/mesh/push.rs`).

#### What is left to hide

Even with the credentials the servers see something (D-75); from the
most to the least revealing: the addresses of the hub and its clients, their online times
and the volume; a stable pseudonym per device; the group tag; how many devices there are;
when the root changes; the root key. Decided:

- **The forwarder stores nothing about a group** but a keyed hash of each period's tag, the
  version of its newest credential and a hash of its period key, enough to refuse an older
  credential. The relay keeps pseudonyms, not
  device IDs.
- **Padding.** The credentials' lists are padded to 4, 8, 16 and up to 256 entries, so the
  count of devices shows only roughly.
- **Rotating keys and pseudonyms.** Each device's server key and the tag the servers see
  change with each period, so a server cannot link a device or a group across periods; the
  hub's WireGuard key, its AmneziaWG settings and its VLESS user ID change with them, all at
  once.
- **No logs.** The forwarder and the relay on `cbb.tools` keep no logs and no addresses on
  disk, with a hardened systemd unit; a bench case checks it, and the docs say what the
  hosting provider still sees and that a system VPN hides the user's address.
- **No transparency report or warrant canary**: the defence is that the servers hold almost
  nothing.

### Admin phones, the devices list and revocation

A user may have several phones, for example an iPhone and an Android phone. All of them join
the one group, and any of them can be an **admin**: it admits and removes devices as far as
the root lets it, so losing one phone loses nothing. Every app shows the whole group, and an
admin removes a device in two taps. The wire format is in section 10 of
[protocol.md](protocol.md).

**Keys.** No key ever leaves the Secure Enclave, StrongBox or HUKS where it was made, so two
phones never share a key. Instead:

- The phone that makes the group holds its **root key** (protocol section 9). The group's
  **recovery key**, on paper or a YubiKey, is the only way to change the root.
- Every admin phone has an **admin key** of its own, which the root names in that phone's
  device record with its powers (`admit`, `manage`, `remove`, `remove-admins`, `freeze`,
  `thaw`, `hub`). Root and admin keys sign only when the user confirms with Face ID, Touch
  ID, the fingerprint or the passcode, so a locked phone in a thief's hand signs nothing.
  Aurora OS gives an app none of these, so its app asks for a PIN of its own, which the TEE
  checks and counts (D-94).
- Each phone also has a separate member key, as every member has, for its everyday
  connections; that key needs no confirmation. Members present it in the TLS handshake and
  take a peer whose key the records name (D-105).
- Making a second phone an admin: the second phone joins as a member, as every device does
  (D-148); it offers its admin key as it joins and in its hellos, and "Make it an admin" on
  the root phone writes that key into its device record. There is one button to join, never
  one to join as an admin, and an invitation names no kind of device. Only the root makes
  admins.

**The devices list.** Every admission produces a signed **device record**: the device's key,
its name, its role and system ("Computers, admins and the operating system" below), its rights
and, for an admin, its admin key and powers. A removal is a signed `revoke` record. The records
form one set that every member keeps and gives to every peer it meets, so all members, and
every app, show the same list. What the list says follows from the set alone, never from the
order in which records arrived, so the group always converges; the set stays within fixed
rooms per signer, and the root's checkpoints settle what it keeps (protocol section 10).

Every app and the command line show it:

- The phone apps: a **Devices** screen (see [apps.md](apps.md)) with every device, its role,
  an admin mark, whether it is online now and when this phone last saw it; on an admin phone
  each row has "Remove".
- The command line on every computer: `cbb status` prints the same list;
  `cbb remove <name or ID>` removes a device; it runs where the computer is the root or an
  admin, and elsewhere says so.
- The Mac app and the tray app on Linux and Windows show the same list from the same
  records.

**Removing a device.** The root or an admin signs a removal naming the device's keys: its
member key and, for an admin, its admin key. The record spreads to every member that is on,
and each refuses the removed keys at once: running connections with that device are closed,
and new handshakes fail. The devices a removed admin admitted stay as far as the root's
checkpoint keeps them, which the root's writer writes before the removal (protocol section 10,
"Checkpoints"). A member that
was off gets the record from the first member it meets. A removed device need not learn that
it was removed: the group refuses it and gives it no records. An admin key whose device stays
silent for 35 days loses its rights (`records::set::ADMIN_SILENCE_MS`).

**Losing a phone.** On the root or another admin: Devices, the lost phone,
"Remove". If the lost phone held the root key, the user changes the root with the group's
recovery key on a phone or a computer in hand (`cbb recover`, the apps' change-root screen):
it makes a new root key, the change is signed by both halves of the recovery key, and the new
root re-issues the devices the person keeps, so no device has to be paired again; the old
root's admin keys lose their rights for good (protocol section 10, "A change of root"). A thief
who knows the lost phone's passcode can act as an admin until the phone is removed.

**A computer as admin.** The root can also make a computer of its group an admin, for a user
who would rather admit and remove devices from a terminal. A computer offers an admin key
when it pairs with the root, and `cbb admin` or "Make it an admin" on the root writes it into
the computer's record (D-118). From then on the computer admits devices with `cbb pair` and
removes them with `cbb remove`, as far as its powers go; it makes no admins and never removes
the root. Its key is a file where the computer has no TPM, so a thief with the computer can act
as an admin until another admin removes it; that is the price of the convenience, and why it
is a choice, not the default.

**Groups that a computer created** have a root and admins as a phone group has, and any
device but the root is removed by a record ("Computers, admins and the operating system"
below).

### Members, capabilities, admins and the operating system

The decisions are D-50 to D-53, and D-89 for the one role `member` with capabilities.

**The operating system is not the role.** Each device states its operating system in `os`,
in the pairing Info, in its hello and in its device record: `linux`, `windows`, `macos`, `ios`,
`android`, `watchos`, `wearos`, or `none` for firmware without one (the ESP32). The `os` is shown, never trusted for anything else. The **role** says only what a device does in the group:

| Role     | Devices                                     | What it does                                                    |
|----------|---------------------------------------------|-----------------------------------------------------------------|
| `member` | a computer, Raspberry Pi, router or board with the service | listens on the member port; what more it does its capabilities say |
| `phone`  | a phone with the app                        | dials every member, never listens for members                   |
| `watch`  | a watch, through its phone                  | shows the group; an admin watch signs on the wrist (D-140)       |
| `leaf`   | a small device with firmware (an ESP32 board, a lock) | takes frames of at most 16 KiB; a guarded leaf is a lock or a door |

A member's **capabilities** (protocol.md, section 4) say what it can do
beyond syncing: `admin` (it can hold an admin key; only the root makes it an admin), `dials` (it dials the other members; of two that dial, the lower device ID does)
and `hub` (it may be chosen as the group's hub). Its device record names them, and its
hello and its pairing Info say them.

| Device                                      | `admin` | `dials` | `hub` |
|---------------------------------------------|---------|---------|-------|
| Linux, Windows, Mac, Raspberry Pi, router, Pi Zero W | yes | yes | yes |
| the Pi inside a ZX Spectrum Next (only through the Next's UART, on only while the Next is) | yes | yes | no |

Publishing on every network is a local setting of the device, not a capability. The Mac is
a member like the others. A phone with the app, an iPhone or an Android phone, has its own
member key and the role `phone`. `cbb status` and the Devices screens of the
apps show each device's system (Linux, Windows, macOS, iOS, Android, or "device" for
firmware) and mark the root and the admins. A device's record takes its `os` from the
pairing Info; when a device's hello states another `os` than its record, an admin that
meets it signs a new record.

**Who dials whom.** Between two computers the one with the lower device ID dials; if it
has not connected within 30 seconds, the other dials as well, and of two connections
between the same pair the one the lower ID dialed stays. Computers dial the members
that do not dial (no `dials` among their capabilities); phones dial everyone. The installers open the member port in the system's
firewall on every system, with the user's consent.

**Keys: the creator and the admins.** Any computer can create a group, a Mac included.
Every new group gets a root key and a recovery key, as a group a phone creates has, and the
creating computer holds the root key and is the group's **root**. Every other computer gets
only its member key: no root or admin key reaches it by joining. A computer offers an admin
key when it pairs with the root ("A computer as admin" above); the root makes it an
**admin** with `cbb admin <name>` on the root computer or "Make it an admin" on a root phone,
by writing that key into its device record with the one set every admin gets
(`records::body::admin_grants`: admit, manage, remove, remove admins, freeze, thaw, hubs;
D-148). An admin admits devices, signs records and removes devices and other admins; only the
root makes admins.

**Removing a device.** Every device except the root is removed with a removal record, as in
a phone group, without a new group:

- a member that is no admin: its member key is removed, and that is all;
- an admin: its member key and its admin key are removed, and the devices it admitted stay as
  far as the root's checkpoint keeps them. The root or any admin removes an admin (the power
  `remove-admins`), or freezes it first ("Who may remove an admin" below). The group's root
  stays;
- the root: nobody removes it. A lost root is replaced with the group's recovery key (`cbb
  recover`, the apps' change-root screen), on any device the person has in hand; no admin
  takes the group over (D-117).

### Who may remove an admin

**The rule.** Every admin has the same set, whatever kind of device it is and whatever keeps
its admin key (D-148): the Secure Enclave or the Keystore behind Face ID or the fingerprint, a
TPM or a Mac's Secure Enclave that signs unattended, or a file. Any admin removes any other
admin (`cbb remove`, Remove in the apps), and **any admin freezes any other admin** (`cbb
freeze <name>`): from then on the frozen admin is no admin, nothing it signs counts beyond the
records it signed before, its connections are refused, it gets no records and so learns
nothing of the group until it is unfrozen and connects again, and it cannot paste. Any admin
then decides: Unfreeze in the apps (`cbb unfreeze`) makes it an admin again, Remove takes it
out for good. Nobody freezes or removes the root. How the records say it is in protocol
section 10, "Removals and freezes keep what the author saw".

**Why one set.** A device whose key signs unattended (a server with a TPM, a Mac mini that is
always on) is often the admin a person relies on most, and splitting admins by what protects
their keys leaves such a group with no device that can undo a stolen admin. The person who
makes a device an admin accepts the risk that whoever holds it acts as an admin, other admins'
removal included. A key in a file is the easiest to steal, so it is never an admin's: such a
device can still be a hub that only passes copies on (D-151).

**Freezing first.** A freeze stops a stolen admin at once from any admin device and loses
nothing: what the frozen admin did before stays, and an unfreeze undoes it. A removal cannot
be undone. Two admins that freeze each other both stay frozen: a freeze counts whoever signed
it, so the rule does not depend on which freeze came first, which no member can tell. A freeze
lists the frozen admin's records that stay, so records of that admin that reached nobody
before the freeze are lost with it; they were signed after the theft at the earliest, or can
be signed again after an unfreeze. The root stays above every admin, and the recovery key
above the root.

**Rejected.** A time limit after which a freeze lapses (a thief would wait it out), and votes
among admins (a group has one or two admins, so a vote decides nothing).

### Remote paste

An admin device sends a text to one chosen member and has it pasted where that member's
focus is: a window, a terminal, a text console. Nobody touches the target. It is meant for
devices without a keyboard (a Raspberry Pi on a TV, a kiosk, a console login). For
running commands on a headless Pi, SSH stays the better tool; remote paste reaches what SSH
does not, the screen's own session.

#### Who may paste where

A device in a group trusts its admins: they already admit it and remove it, and every
device of a group is its owner's. So **remote paste is on, with Enter and the text
consoles, from the moment a computer or small device joins** (D-152), and its own user
turns it off there (`cbb paste-receive off`, a switch in the apps); an admin turns it off
from afar, never on. While it is on, every admin may paste on it with no further consent. The admins are the root and admin phones, the admin computers of a phone group,
and in a group a computer created the root computer and the admins it made. Members that
are not admins never send. Besides the switch, the target's user sets up only the
permissions the operating system demands once (below); without them the system refuses the
input, and the sender is told so. The ZX Spectrum Next is the one exception: its own user's
`.cbb install` turns remote paste on there, Enter too, and says so (D-81); the Next holds
no secrets and BASIC's lines need Enter.

- **Enter and root consoles are off by default** even when remote paste is on: the `enter`
  flag is refused, and so are the Linux text console helper and a tmux session of root,
  until the device's user turns each on there (`cbb paste-receive on -enter`,
  `-console`). A line break would run what comes before it in tmux, on a console, in
  typed text and in a desktop's shell or console window that does not take a paste
  bracketed (cmd.exe, sh), which no target can tell, so without the leave for Enter such
  a text is refused on every target. So a paste can at most put text in front of the
  user, not run it.
- **The user's own consent, as that user.** The service's switches alone do not make a
  session press Enter or skip the lock check: `cbb paste-receive on -enter` and
  `-no-lock-check` also write them in the settings of the user who runs it
  (`paste-consent.json` in the user's cbb settings folder, under `sudo` for the user who
  ran it and for root, whose text console helper reads root's), and the session's agent,
  the tmux and console helpers and the Mac app press Return (after a paste, or for a line
  break typed or put on a console) or skip the lock check only when that file allows it
  too. The service's account cannot write it, so taking that account does not let it type
  and run a command in a user's session. The Next's consent is its own `.cbb install`.
- **Any admin turns it off on any member** with a signed command, like sync on and off
  (D-55), when an admin device is lost: it takes effect at once, needs no consent, and only
  the device's own user turns it on again.
- **A stolen admin is cut off quickly.** Any other admin, a computer included, freezes it
  with one action (`cbb freeze`, "Who may remove an admin" above): from then on nothing it
  signs counts on any member, pastes included. The root or any admin then removes it
  (`cbb remove`, Devices in the apps), which revokes its member and admin keys together.
  Any admin can also turn remote paste off on every member at once (`cbb paste-receive off
  -all`).

#### How the text gets in

Two methods: **paste** (write the text to the target's clipboard, then press the paste
keys) and **type** (send each character as a key). Paste comes first: it does not depend
on the keyboard layout, it is fast, and a terminal with bracketed paste does not run a
pasted newline before the user sees it. The `enter` flag presses Enter afterwards, after
the text whichever way it went in.

**The computer chooses.** The phones send every text as a paste, with no switch for
typing; the desktop targets then choose themselves (`connector.PutIn`, and the same rule in
the Mac app's `Injector.inject`), since only the computer sees where the focus is:

1. A window that shows another computer's screen or a virtual machine (Remote Desktop,
   the Windows App, VNC viewers, Screen Sharing, AnyDesk, TeamViewer, RustDesk, Parsec,
   Hyper-V, VMware, VirtualBox, QEMU, UTM, Parallels; `connector.RemoteApp` by program
   or `WM_CLASS`, the Mac app by bundle ID) is typed into at once: a paste would reach
   only that program's own clipboard, typed keys reach the field on the other side.
2. Otherwise the text is pasted. Where the system lets a program read the field with the
   focus (Accessibility on the Mac, `WM_GETTEXT` of the system's edit controls on
   Windows), the target reads it before and for 700 ms after the paste; a field that did
   not change took no paste, and the text is typed into it instead. A field that cannot
   be read, or a focus that moved, counts as a paste that went in.
3. A secret and a password field are never read: they are pasted, and a secret is typed
   only when the paste itself failed.
4. Never both ways, so a text never goes in twice. A text typed instead is at most 4 KB,
   and one with line breaks is typed instead only where the user allowed Enter, since
   typed lines press Return. Wayland lets no program see the focused window or its field,
   and GNOME and KDE take no typed keys, so there a paste stays a paste.

`cbb paste -type` still asks for typing on purpose.

| Target | Method | Limits |
|---|---|---|
| Linux, X11 | the desktop connector: clipboard and primary, then Shift+Insert through XTEST, and the clipboard's text back after 500 ms unless the user copied meanwhile; typing through XTEST on spare keycodes that get each character's keysym in every column, so Shift and the layout do not change it, and no keysym again afterwards | only in an X11 session: in a Wayland one XWayland's keys reach only X11 programs; XTEST events pass a locker's keyboard grab, so the lock check below decides |
| Linux, Wayland with `zwp_virtual_keyboard_v1` (sway, Hyprland, labwc) | the desktop connector: the clipboard and primary through data-control, then Shift+Insert, and the clipboard's text back as on X11; typing through the virtual keyboard with a keymap of its own, one key for each character by its Unicode keysym, a new keymap for every 247 different characters | the compositor must offer the protocol |
| Linux, Wayland on GNOME and KDE | the RemoteDesktop portal (version 2, `ConnectToEIS`) with the ei protocol (`internal/ei`, a client of libei's wire format that only sends keys): the first paste opens the portal's dialog on the device and is refused meanwhile, so the sender pastes again once the user allowed it; the restore token the portal returns (`~/.local/state/cbb/portal-restore-token`) keeps the consent for later sessions; the keys are Shift+Insert after the clipboard write, and Enter | paste only: the keys follow the user's layout, so typing is refused; a declined dialog refuses until the user signs in again; a lost token asks again on the device |
| Linux, uinput (GNOME and KDE without the portal's dialog, setups without the portal) | the uinput helper (`cbb paste-helper uinput`, the `cbb-uinput` unit that `install.sh --uinput` adds): root with no capability holds a uinput keyboard with only Shift, Insert and Enter, and listens on `/run/cbb-keys/keys`, mode 0660 in the service's group; the desktop connector writes the clipboard and asks it for Shift+Insert, then Enter. When it is installed the desktop connector uses it before the portal, since the user chose it and it asks nothing on the screen | the device's user turns it on apart from remote paste, since a uinput keyboard can type anywhere; so the helper presses no other keys, and only for a remote paste that the service took under the switches and handed to that desktop session: each `inject` to a `desktop` watcher carries a grant, the connector hands it to the helper, and the helper asks the service on the control socket (`keys`, as root) whether it may press the paste keys, once, and then Enter, once and only when the command asked for it; the grant ends with the session's answer. And only for the user of the graphical session active on seat0 (the caller's credentials against logind), never on a login screen, and refuses while the session is locked or a locker runs; paste only, as with the portal |
| Linux text console | the console helper (`cbb paste-helper console`, the `cbb-console` unit that `install.sh --console` adds): TIOCSTI on the active virtual console, as root with only `CAP_SYS_ADMIN`, which works also where the distribution turns `dev.tty.legacy_tiocsti` off (Ubuntu, Arch); bytes, so any UTF-8 the console font shows | text consoles only (`KDGETMODE`), with a user logged in on them (logind), never a login prompt; refuses while vlock or physlock runs |
| Linux, tmux | `cbb paste-helper tmux`, which cbb.conf starts once per tmux server: `load-buffer` and `paste-buffer -p` (bracketed when the program asked for it) into the active pane of the attached client used last, or `send-keys -l` given on standard input, never in the arguments | no root needed; refuses when no client is attached or it is locked; root's tmux counts as a console |
| Windows | the clipboard agent in the user's session (`internal/winpaste`), a Remote Desktop session included (the service in session 0 cannot inject): the clipboard and Ctrl+V, and the clipboard's text back as on Linux, or `SendInput` with `KEYEVENTF_UNICODE`, one key per UTF-16 unit, so no layout changes it | UIPI drops input into elevated windows without an error, so the agent compares the foreground window's integrity level with its own and refuses with that reason (`uiAccess`, which needs a signed binary, is not used); never on the secure desktop (UAC, the lock screen), which the agent cannot open as the input desktop |
| macOS | the Mac app (`apps/macos`), which holds the Accessibility permission: pasteboard and Cmd+V through `CGEventPost`, or `CGEventKeyboardSetUnicodeString` | the permission is granted to the app once in System Settings, and again after each update of an app signed ad hoc (a development build); the app's settings show when it is missing, and a paste then refuses with that reason; a Mac without the app open (or with Homebrew only) refuses saying it needs the app; Secure Event Input (password fields, Terminal's Secure Keyboard Entry) and the lock screen refuse it |
| Android, Aurora OS, HarmonyOS | none: a phone answers that it takes no remote paste | sender only |
| iPhone, iPad | not possible: iOS lets no app put text into another app | sender only |
| A small Linux device | the console helper or tmux, as on Linux | as Linux |
| Nano ESP32 | none: the firmware does not sync and takes no commands; its USB keyboard (`esp32/`, `usb.rs`) types only what its console's `type` gives it, in a `console-type` build | only the characters of the layout set on the board, which must match the host's |
| ZX Spectrum Next | none: `.cbb` runs only when started | |

**Images and files.** A remote paste carries a copy of images or files too, so that a
photo sent from the phone lands in the chat or document that has the focus on a computer.
The sender makes an ordinary copy of them in the group (it reaches every device's clipboard,
as any copy does) and signs a `paste` command of kind `media` that names that copy. The
receiver fetches the copy as it fetches any, writes it into its clipboard in the forms the
system knows (an image, formatted text, or files as a file manager copies them, so that a
program takes files and not their paths), and presses only the paste keys of the table above:
Shift+Insert on Linux, Ctrl+V on Windows, Cmd+V in the Mac app. Typing them is not possible,
and tmux, a text console, a Bluetooth keyboard and a TV refuse them with that reason. The
receiver takes only a copy that is sealed to the sender's device too, so a paste never puts
in a copy its sender could not read. Senders: `cbb paste -on DEVICE FILE...` (`-image` for one
PNG or JPEG as an image, `-copy` for the group's current copy).

**The lock check.** Synthetic input does not stop at a lock screen: XTEST events pass a
locker's keyboard grab, and a uinput device is a real keyboard to the compositor, the
display manager and the text console. So every target checks right before it injects that
its session is active and not locked (logind's `LockedHint`, a locker that runs only while the screen is locked and tells logind nothing, such as swaylock or hyprlock, `org.freedesktop.ScreenSaver`,
X11's MIT-SCREEN-SAVER, `CGSessionCopyCurrentDictionary` on the Mac, `OpenInputDesktop` on
Windows) and refuses otherwise. Where nothing says whether the session is locked (Linux or
FreeBSD without logind, logind not answering, or no `LockedHint`), a target refuses too, as
it does not know; the device's user may let it paste then (`cbb paste-receive on
-no-lock-check`), and a locker that runs still stops it. Lock, login and disk-encryption
screens are never typed in software; only a USB keyboard such as the Nano ESP32's reaches them, typed on purpose.

Senders: the iPhone and Android apps (a "Paste on…" action with the devices list) and admin
computers (`cbb paste -on DEVICE`, from standard input or the clipboard).

#### The command

A `paste` command is signed like a record (protocol section 10) and never stored. Its
body carries `v`, `type` (`paste`), `group`, `by`, `to` (the target's device ID), `id` (128
random bits), `time_ms`, `expires_ms` (at most 30 seconds later), `mode` (`paste` or
`type`), `enter`, `kind` (`text` or `secret`) and `text`, inside the signed body.

- The sender sends it on its connection to the target, or, without one, to the members
  that have one; a member passes a command it has not seen (by `id`) only towards `to`,
  unchanged. The text is not a group event and is not synced.
- The target checks that the signature verifies to a root on the path and the signer is an
  admin whose keys are not revoked, that `group` and `to` are its own, that `expires_ms` is
  in the future and `time_ms` at most 60 seconds ahead of its clock, and that `id` is not
  in its replay cache (kept until expiry). A target whose clock is not set (a Pi without a
  clock before NTP) refuses with that reason.
- It answers with a result that goes back the same way: `done` once the text is in,
  `refused` with a reason, or `failed` with the underlying error, which the sender shows in
  debug mode.

The signature, not the connection, says who sent it, so a member that forwards a command,
such as the hub, cannot forge or change it.

#### Safeguards that need no consent

- Control characters other than newline and tab, escape sequences and invalid UTF-8 are
  removed. At most 4 KiB when typing and 1 MiB when pasting.
- A phone signs with its key in the Secure Enclave or the Android Keystore, behind Face ID
  or the fingerprint: on an iPhone one prompt for a few minutes of pastes, on Android one
  for each paste, since the Keystore checks the prompt for each signature.
- The target shows a notification ("Pasted from iPhone", with the sender's name)
  and keeps a log of the last 100 pastes: sender, time, length and result, never the text.
- At most one paste a second and 30 a minute from one sender.
- A `secret` paste is never logged, and the clipboard is cleared after it.
- Over the internet only inside the group's tunnel, under the rules of "Sync over the internet".

**A stolen admin device.** A phone cannot paste without its owner's face or finger. An
admin computer signs without a face or a finger, so a thief with it can paste text on the
members whose users turned remote paste on, but presses Enter and reaches root consoles
only where those were turned on too, and only until another admin freezes it or turns
remote paste off, or the root or another admin removes it; removal reaches every member through the
records, and from then on its commands fail the signature check. An admin key in a TPM or the
Secure Enclave ("Device keys in hardware" below) narrows this to a thief who also has the
computer running.

### Quick actions

Quick actions (D-71) reuse remote paste's signed commands, and are on from the join as
remote paste is (D-152). How to use them is in
the guide, [quick actions](guide/quick-actions.md).

One button runs an action on a member: in the phone apps, or with
`cbb action -on <device> <action>`. Running commands on another machine is the most dangerous thing
the group could do, so the rule is that **the network never carries a command**: every
action is defined on the member that runs it, and the button sends only its name.

#### Presets and the user's own

- **Presets**: lock the screen, sleep, reboot, shut down, cancel a pending shutdown, restart
  the service. Each is on once the device joins and its own user turns it off there, as with
  remote paste (D-152).
- **The user's own**: added on the device itself, with a name and a command line,
  `cbb action add <name> -- <command>`, a program by its full path with fixed arguments and
  no shell, which must end within 15 seconds. The command takes no arguments from the network, so nothing a sender writes reaches a shell.
  It runs as the desktop user, and only as that user set it: `cbb action add`, run as the
  user (under `sudo`, for the user who ran it), also writes the command to `own-actions.json`
  in the cbb folder of the user's settings (`os.UserConfigDir`), and the agent runs a command
  the service names only when that very command is there for the action. The service's
  account cannot write the user's settings, so it cannot make the user's session run a
  command of its own. An action that needs root, like reboot, gets exactly that right: the
  Linux installer writes the polkit rule for the presets, which the service runs only while
  they are on (D-152), `cbb action disable` as root narrows the rule again, and an action of
  the user's own that needs a sudoers line gets it only after a prompt that lists what it
  grants (D-71):
  - on Linux the service's unit sets `NoNewPrivileges=yes`, so sudo cannot work for it: the
    presets go to logind over D-Bus with a polkit rule, and sudoers lines are only for
    actions the agent runs as the desktop user;
  - on a Mac, the loginwindow Apple events for the presets, and a sudoers line for a forced
    shutdown;
  - on Windows the service runs as `NT SERVICE\cbb` with almost no rights, and the
    agent runs the presets as the signed-in user; for a PC with nobody signed in the service
    gets `SeShutdownPrivilege` and nothing more.
- **Turned on only on the device.** Every action, preset or own, is on once the device
  joins (D-152); its own user turns one off there and on again (`sudo cbb action enable
  NAME`), never a command from the network; a request for an action that is off is refused
  with that instruction. Any admin may turn actions off remotely.
- The member lists its actions in its hello, so the apps show them as buttons.
  A preset may ask for a second tap (reboot, shut down).

#### Checks on the member

The command is signed by the sender's admin key and checked by the member, as a remote paste
is: the action exists and is on, the signer is an admin that is neither removed nor frozen,
the signer's kind is allowed for that action (each action lists the kinds that may run it:
the root, admin phones, watches, admin computers; all admins by default), and the command is
fresh and not a replay. Reboot and shut down are allowed by default only to admins whose key
is in hardware (the phones, the watches, computers with the key in a TPM or the Secure
Enclave), and the device's user can change that per action; the phones ask for a second tap.
Commands are limited per signer, so a stolen admin cannot reboot a member in a loop. The
member answers with the exit status only, never the output. Any admin turns quick actions off on any member
with a signed command, and the member logs every action it runs and who asked.

#### Where

Linux, Mac and Windows run actions: the presets of the system through logind on Linux, and
the user's own and, on a Mac and Windows, every preset through CBB's agent in the user's
session (its watch takes `act` and answers `acted`); the phones send only, since iOS runs nothing for another
device and Android would need more rights than the app should hold.

### Secure updates

A program updates only to a release the project signed, from whichever server, so that a
server, the network or a stolen GitHub token cannot slip in another build or an older one
(D-69). How to use it is in the install guide, [updating](guide/install.md#updating); the
wire format and the keys are in docs/protocol.md, section 16.

#### The signed manifest

- **Two tiers of keys.** Two **root keys**, each on its own hardware key (YubiKey) kept
  apart, in a spare PIV slot with the PIN and a touch for every signature, certify the
  **release keys** in `keys.json`, which expires and is signed again regularly. The programs
  pin the root keys, so a lost release key is replaced by a new one a root certifies, with no
  reinstall, and a thief of a release key cannot rotate to a key of their own.
- **Two signatures.** Every key has two halves that sign together: a P-256 key and an
  SLH-DSA-SHA2-128s key, whose signatures hold when a quantum computer breaks P-256. Where the
  P-256 half lives in hardware, the SLH-DSA half is a file encrypted to that same hardware and
  opened only to sign. Each file is a body with its signatures, and each has a `type`, so one
  kind is never taken for another.
- Each release gets `release.json`: the version, the date, the channel, the lowest version
  that may update to it directly, and the SHA-256 and size of every file, with the hashes of
  the binaries inside each archive and the Docker image's digest. A small `stable.json`
  names the current release of the channel with a sequence number and an expiry of 14 days,
  so a mirror cannot freeze a device on an old release. GitHub releases are immutable, so it
  lives with the current `keys.json` in the repository's branch `channel`. A **channel key**
  on cbb.tools, which `keys.json` certifies for channel files only, signs it again twice a
  week with the same release, and a scheduled workflow checks it and commits it to the
  branch: GitHub holds no key and cbb.tools no GitHub token. A stolen channel key can only
  hold the channel on a release the project signed; the next `keys.json` drops it.
- **The key never sits in CI.** The release workflow builds the files and the Docker image
  into a draft and stops. `release-sign publish` on the owner's Mac checks the build
  attestations against the tag the owner pushed, signs, checks the result under the pinned
  roots and publishes the release, after comparing the files GitHub serves with those it
  checked, just before and just after publishing (one that differs after is deleted). Only
  then a second workflow checks the signature and updates Homebrew. A stolen GitHub token can
  publish files but not a manifest any program accepts.
- **The installer itself.** `get.sh` and `get.ps1` check everything they install, but nothing
  checks them before they run: `curl | sudo sh` runs what the server sends. The release
  notes therefore give the install line that downloads `get.sh` and checks its SHA-256
  first, and `release-sign publish` refuses notes whose SHA-256 is not that of the `get.sh`
  it signs into `release.json`.
- The check refuses a signature that fails, an expired `keys.json` or `stable.json`, a
  version lower than the highest the device has ever seen (not only the installed one), and
  a file whose SHA-256 differs. `get.sh` and `get.ps1` carry the root keys and check the
  manifest with openssl or .NET (macOS and nearly every Linux have openssl, Windows has
  .NET). Without a way to check they stop, since the sums come from the same server as the
  archives; `CBB_VERIFY=skip` installs unchecked for whoever chooses to.

#### Where updates come from

- GitHub Releases is the source, and `https://dl.cbb.tools/` mirrors each release with the
  same files and signed manifests, on a name of its own, apart from the forwarder. A setting
  names another mirror or turns the check off. Since the signature is checked, neither is
  trusted.
- Members pass the signed manifest and the archives to each other inside the group, so about
  one device per group asks the internet; each still checks the signatures itself
  (protocol section 16, "In the group": `release_seq` in the hello, the `release` message).
  The service keeps the archive `cbb update` installed and serves it by its hash, and
  `cbb update` on another member takes it from the group before it downloads.
- A device that syncs over the internet over VLESS reaches the mirror only inside VLESS, through
  its hub's forwarder, which lets a registered group's VLESS user ID reach the mirror on its
  own server and nothing else, so the server gives no way to the internet. When neither
  GitHub nor the mirror answers, `cbb update` takes the signed release the group passed to
  its service, and the archive from the members. With AmneziaWG, whose devices reach the
  internet through no server of the project, the hub's `cbb update` downloads the archives
  its group's members install, as their hellos name them, and its service serves them inside
  the tunnel.
- An update check tells the server the device's address, its system and its version. It is
  at most once a day, sends no group data and works with sync over the internet off. The
  documentation says so, and the check can be turned off.
- The service's egress limit (D-61) allows only the group's servers, so the service never
  downloads updates itself. `cbb update` runs as its own short-lived process, from a timer
  (systemd, launchd, a Windows scheduled task as SYSTEM, cron on OpenWrt and FreeBSD) or by
  hand, with only the update servers allowed.

#### Per platform

- **Linux, OpenWrt, FreeBSD, macOS and Windows from `get.sh`/`get.ps1`:** `cbb update`
  (`member/src/update.rs`, `update_os.rs`; `-check` only reports) downloads the archive with
  the system's curl (or wget, except on OpenWrt), checks the manifest, the archive and the programs
  in it, and installs with the new release's own installer, which replaces files by rename or
  after stopping them, never over a running program, and keeps the user's answers. On
  Windows `cbb update` runs from a copy in its own folder, since `install.ps1` stops every
  program in Program Files\cbb, and new programs must have the installed ones' Authenticode
  signer where those are signed. If the service does not report the new version within a
  minute, it installs the previous programs again with the same installer and keeps a list
  of failed versions, which later checks skip. Off by default: the installers ask "update
  automatically?" as they ask about the firewall (`--auto-update`), and `cbb update -auto
  on|off` changes it later.
- **Homebrew, winget, Docker and distribution packages:** these update through their own
  tool. The installers record the method (`get`, `brew`, `winget`, `package`); the Docker
  image runs no installer, so a copy with none recorded counts as `docker` where the image's
  `CBB_CONTAINER=docker` is set. `cbb update` prints the tool's whole command instead of
  replacing files (`update::method_command`: `brew upgrade cbb` and the Homebrew `install.sh`
  step, `winget upgrade HunterEwok.cbb` and `cbb install`, `docker compose pull && docker
  compose up -d`, `apk update && apk upgrade cbb` on OpenWrt), and the service gives the
  same command in its status (`update_command`), which `cbb status` and the apps show
  instead of an update button. The release workflow publishes the formula and the winget
  manifest from the same sums.
- **The tray app** checks with the service and shows "Update to X" with a button that runs
  `cbb update` through UAC or pkexec, like its other admin actions; for a copy a package
  manager installed it shows that manager's command instead.
- **The Mac app** comes in the release's installer package (`packaging/macos/pkg.sh`) and
  through Homebrew; it has no updater of its own. Its "Update to X" runs `cbb update`, and
  for Homebrew's copy it shows brew's command to copy into Terminal instead.
- **Android, sideloaded APK:** the app checks the manifest, downloads the APK, checks its
  SHA-256 and that its signing certificate matches the installed app's, and hands it to
  `PackageInstaller` (`ApkUpdate.kt`, docs/apps.md, "Updates"). On Android 12 and later an
  app that installed itself can update without asking each time
  (`USER_ACTION_NOT_REQUIRED`), and the user turns that on in settings. Installed from a
  store, the app leaves updates to the store.
- **iPhone and the watches:** only the App Store and TestFlight update them; the app shows
  that a newer version exists.

#### In the group

Each device's hello carries its version. `cbb status` and the tray app mark devices that run
an older version than the newest signed release the group passed around.

### Versions in one group

A device works in a group with devices of its own release (D-131), so every device of a
group is updated to the same release, and the format of the records and messages may still
change from one release to the next. The records already leave room for later
versions: a record of a later `v` is kept and passed on in sync, never applied, and the
device tells the user to update ([protocol](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 10, "Records of a later
version"). CI's `tools/e2e/upgrade.sh` updates members of the last published release to the
build under test, one at a time. A group of 0.5 is not carried over: 0.6 reads no records of
version 1, so each member leaves such a group at its first start, keeps its settings, and the
group is set up again once.

## 7. Deployment view

Where each part runs and how it is installed:

| Device | Processes | Installed by |
|---|---|---|
| Linux, FreeBSD | the service as a system service (systemd, rc.d) under its own user; the agent (desktop connector) in each desktop session; optional helpers for uinput, tmux and the text console | `get.sh` and `install.sh`, Docker |
| OpenWrt, OPNsense | the service under procd or rc.d, limited to the LAN zones | `get.sh`, the package feed, the OPNsense plugin hook |
| macOS | the service as a LaunchDaemon, the pasteboard agent as a LaunchAgent, the Mac app | `get.sh`, Homebrew |
| Windows | the service as a Windows service, the agent at sign-in, the tray app | `get.ps1`, `install.ps1`, winget |
| Android, iPhone, watches, TVs | the app, with its kit and the tunnel library in its process | the APK in each release; TestFlight for the iPhone |
| Small Linux devices, ESP32 | `cbb` as a system service, without its helper; the firmware | `get.sh --no-helper`; flashing |
| A server | `cbb forward` or `cbb relay` as a hardened systemd unit, or the Docker image | [running your own servers](admin/self-hosting.md) |

The ports, files and logs of each are in [devices, ports and files](reference/devices.md).

### OpenWrt routers

How to install it is in the [install guide](guide/install.md).

A router has no desktop and no clipboard of its own, so on a router Connect Beyond Borders is
infrastructure, not a place to copy and paste:

- **The hub for sync over the internet.** The router is always on and is the device with the
  public address, so it needs no port forwarding: it opens the hub's UDP port on its own
  WAN.
- **An always-on member on the local network.** Phones and small devices sync through it when no
  computer is on.
- **A member on every subnet.** A router sits on the local network and the IoT subnet at
  once, so a device on the IoT subnet syncs with the router directly, and the router passes
  its events on as every member does. No rule from the IoT subnet into the local network is
  needed, only one that lets the IoT subnet reach the router's member port.
- **Not a place for remote paste or the group's keys.** It has no screen to paste on. It
  should join as an ordinary member, never as the creator or an admin: root and admin keys do
  not belong on a box that faces the internet.

#### One program on routers

A router runs the same `cbb` as every computer, in Rust, without `cbb-helper`, which
only a desktop, a TPM or Bluetooth needs. It can be the hub, with AmneziaWG and VLESS. It
builds for aarch64, armv7 and x86-64 with stable Rust; mips and mipsle are Tier 3 in Rust
(nightly and `-Zbuild-std`, `packaging/mips.sh`) and are built without the tunnel, since
GotaTun needs 64-bit atomics (roadmap item 37).

#### What OpenWrt needs that other Linux does not

- **No systemd.** A procd init script (`/etc/init.d/cbb`) runs the service as
  its own user with respawn, and a UCI file (`/etc/config/cbb`) holds the
  settings: interfaces, port, hub.
- **`/var` is in RAM.** The state goes to `/etc/cbb`, which survives reboots,
  and a file in `/lib/upgrade/keep.d` keeps it across `sysupgrade`. The service writes it
  rarely (the identity, the records, the clock mark), so the flash does not wear.
- **The firewall is fw4 (nftables).** The rules are published by the procd service as its
  data, so they exist only while the service runs: the member port and mDNS from the zones
  the user names (the `lan` zone already accepts input; an IoT zone usually does not), and
  the hub's UDP port from `wan` only while the router is the hub. `uci commit` rewrites
  `/etc/config/firewall` and drops its comments, so the installer writes UCI rules only for
  zones the user names, and removes exactly those. `firewall.sh` learns a `fw4` kind ahead of
  plain nftables, whose rules fw4 would flush.
- **mDNS only on the inside.** Without a list `cbb` announces on every interface. On a
  router that would send the group's names and device IDs onto the provider's network, so
  the service takes a list of interfaces (`CBB_INTERFACES`) for mDNS and the member port, by default the devices of the
  `lan` zone. Avahi, already installed on many routers, keeps working: `cbb` shares port
  5353 with it as it does on desktop Linux.
- **Time.** Many routers have no clock that runs while they are off, and the copies'
  lifetimes and the keys statements' age need the right time, so the service starts after NTP has set the clock: a hook in
  `/etc/hotplug.d/ntp` leaves a flag in `/var/state`, as dnsmasq does.
- **The member port and WAN.** The listener checks the interface each connection arrives
  on, so the member port refuses WAN even when the firewall is opened by mistake; binding to
  addresses would break when DHCP or PPPoE changes them.
- **Packages.** OpenWrt 25.12 and later only, which install `.apk` packages (apk 3); 24.10
  and older (`.ipk`, opkg) are not supported. `get.sh` installs, as elsewhere, and a signed
  apk feed of the project's own on `cbb.tools` is built by the release job
  ([distribution.md](maintainers/distribution.md#the-openwrt-feed)). ASU and owut drop a
  package from another feed on upgrade, and the docs say so.
- **What the base system lacks.** No curl, which `get.sh` and `cbb update` need: the system's
  `uclient-fetch` (also its `wget`) gives up on a header line longer than about 4 KB, and
  github.com sends one with every release download, so the docs start with `apk add curl`
  and `get.sh` stops at once without it. No `useradd` or `sudo`, and no `/usr/local`; the
  socket and state paths are set per platform. CI runs `cbb`'s tests for mips and mipsle
  under qemu-mips.
- **The router's own WireGuard or AmneziaWG** stays separate: `cbb` runs its tunnel in its
  own process (GotaTun with smoltcp) on a port of its own and adds no interface or route.

The security rules of sync over the internet do not change: the router is the user's own
device, the tunnel is the group's own WireGuard, member TLS runs inside it, and nothing but
the hub's UDP port faces the internet.

### Docker

[packaging/docker](../packaging/docker/README.md).

An image with the full service, for the machines that are always on but have no desktop: a
NAS (Synology, QNAP, TrueNAS, Unraid), a home server, a VPS. Like a router, the container is
infrastructure, not a place to copy and paste:

- **An always-on member, and the hub only by choice.** On the local network it keeps the group's events
  while no computer is on. Its keys sit in a file in the volume, so it is never an admin
  (D-151): it serves sync over the internet only as a hub that only passes copies on. The
  service enforces it: in the image (`CBB_CONTAINER`) it makes no group and offers no admin
  key unless `CBB_KEYS_IN_FILE=yes`, and no root makes an admin of a key in a file.
- **A forwarder or a relay on a VPS.** `cbb forward` and `cbb relay` hold no group keys, so
  a container on a rented server is the natural way to run them.
- **Never the creator, and an admin only by choice.** It joins as an ordinary member; the
  root key stays on a device the user holds.

What the image needs:

- **One small image for every CPU.** `cbb` is static and carries its own certificate roots,
  so the image is the binary and nothing else (`FROM scratch`), for linux/amd64, linux/arm64 and linux/arm/v7, published
  to the GitHub Container Registry with each release and carrying the same build
  attestations as the release archives, and a software bill of materials. The documentation pins it by digest.
- **No privileges.** The tunnel runs in the process (GotaTun with smoltcp), so the
  container needs no `NET_ADMIN`, no `/dev/net/tun` and no `--privileged`. It runs as its
  own user with a read-only root file system; the state is one volume
  (`/var/lib/cbb`).
- **Host networking on the local network.** mDNS and the member port must be on the local network, so a
  member on the local network runs with `network_mode: host`; behind Docker's bridge the other devices
  would not find it. A forwarder or a relay on a VPS publishes its ports instead (UDP 8764,
  TCP 443 for VLESS).
- **The host's firewall stays the host's.** The container cannot change it, so `cbb` answers
  the firewall question with No (as `--no-firewall` does): it
  prints the exact rules for the host and says in `cbb status` whether a member on the local network could
  reach it. Its own limit (`internal/netguard`) works inside the container as everywhere.
- **Joining without a screen.** `docker exec -it cbb cbb pair -code` takes the six digits
  of a pairing window in the terminal, as on any server.

### SteamOS

SteamOS has systemd, and in Desktop Mode it is KDE Plasma on Wayland, so the service and the
desktop connector are the Linux ones (data-control for the clipboard, the RemoteDesktop
portal for remote paste). What differs is the file system: `/` is read-only and replaced by
each system update, `/var` is copied to the new image, `/opt` lives in `/home`, and of `/etc`
an update keeps only what a keep list names (Valve's own and the drop-ins in
`/etc/atomic-update.conf.d`). `packaging/linux/install.sh` therefore, when `/etc/os-release`
says `ID=steamos`:

- puts the binary in `/opt/cbb/bin` and its own files in
  `/opt/cbb/share`, and writes that path into the units and the autostart entry;
- writes the service's sysusers file to `/etc/sysusers.d`, with the users of the
  `cbb` group as `m` lines, so that `systemd-sysusers` makes the account and the
  memberships again after an update even if `/etc/group` was not kept;
- names every file it writes in `/etc` in `/etc/atomic-update.conf.d/cbb.conf`
  (the units in `/etc/systemd/system` and their links are on Valve's list already);
- adds `/opt/cbb/bin` to the login shells' path (`sudo` keeps its own, so its
  messages name the whole path).

The program knows this layout by its own path (`member/src/update_os.rs`): run from
`/opt/cbb/bin/cbb`, it keeps cbb update's folder in `/opt/cbb-update`,
since `/var` is small there, and finds `firewall.sh` in `/opt`. Game Mode runs gamescope,
which has no clipboard that a client can read or write, so the Steam Deck syncs only in
Desktop Mode.

### Rootless installs

A rootless install (D-79) is `sh install.sh --rootless`
(`packaging/linux/install-rootless.sh`, `internal/rootless`, `member/src/rootless.rs`); CI
installs and removes a computer and a small device this way.

A system install needs root once: for the service's own account, the system unit, its
sandbox and the firewall. Some users cannot or will not give it, on a computer at work for
example. A rootless install runs the same `cbb`, with or without its helper, as the user's systemd user unit, with
the binary, the state and the settings in the user's home, and the control socket in the
user's runtime directory.

What it costs is what root bought: a separate account that keeps the device's keys from
every other program the user runs, systemd's sandbox and its address limit (D-61 is then the
program's own limit only), the TPM (whose device only the `tss` group opens), the uinput and
console helpers, the firewall rules, and running before the user logs in (unless the user
has lingering). So a rootless device:

- says `rootless` in its hello's `key_store` and gets it as `store` in its device record
  (docs/protocol.md, section 17); a reader that does not know the value takes it as `file`;
- is never the group's root, an admin or a trusted hub, as no device with keys in a file is
  (D-151), nor a hub that only passes copies on: any
  program of the user can copy its keys;
- has remote paste only into tmux and the quick actions that need no polkit rule, which only
  root writes (D-152);
- is shown as rootless in `cbb status` and on the phones' device pages.

A rootless install of `cbb` without its helper loses little more than its own account, since
a rootless install is never the root, an admin or a hub anyway: its text console target (the console helper needs
`CAP_SYS_ADMIN`, so `cbb paste-receive on -console` refuses) and the quick actions that need
a polkit rule (`reboot` and `cancel-shutdown`; `restart` stays). Remote paste into tmux, sync
over the internet and updates work as in a system install. It is not the advice for a router or
a board without a screen: OpenWrt has no user services, and a user service starts at boot
only when an administrator lets the user linger.

The program knows it is one by `CBB_ROOTLESS=1`, which its user units set, or else by its
own path, `~/.local/bin/cbb`, so the user's own commands find the user's service: the
control socket in `$XDG_RUNTIME_DIR/cbb`, the state in
`~/.local/state/cbb`, the settings in `~/.config/cbb`, cbb update's
folder in `~/.local/state/cbb-update` and its timer among the user units. The
admin socket is the user's too, so `cbb pair` needs no `sudo`; it can do little, since the
device holds no key that admits or removes others.

The system install stays the default and the advice. A Steam Deck takes the system install
(above), since its user has `sudo`.

### FreeBSD

FreeBSD runs servers, some desktops, and the gateways OPNsense and pfSense. `cbb` builds for
it with zig (amd64 and arm64, `packaging/build.sh`); the service needs from the system:

- **The service.** An rc.d script that runs `cbb` as its own user through daemon(8), with
  the state in `/var/db/cbb`; `get.sh` recognises FreeBSD and installs it with FreeBSD's own
  `fetch`.
- **The control socket.** As on every system, the socket's file modes decide who may
  connect, and FreeBSD honours them; `cbb` checks no peer credentials. Reading
  them (`LOCAL_PEERCRED` on FreeBSD, `SO_PEERCRED` on Linux) for the log is optional
  hardening.
- **The firewall.** FreeBSD has pf and ipfw; `cbb` detects which one is active and asks as on
  the other systems (the same consent prompt, the same rules: the member port and mDNS from
  the local subnets only, the hub's UDP port while it is the hub). On OPNsense and pfSense
  the rules belong in the gateway's own configuration, which rewrites pf, so there `cbb`
  installs a plugin hook on OPNsense (`plugins.inc.d`, which names the service's pf anchor)
  and prints them on pfSense, with an rc.d `cbb.sh`, since pfSense starts only those.
- **The desktop.** FreeBSD desktops run X11 and Wayland, so the Linux desktop connector
  (`internal/desktop`) is built for FreeBSD too: data control, and remote paste through XTEST
  and the virtual keyboard, started from XDG autostart. The lock check reads the processes
  with ps, since FreeBSD has no logind, and refuses keys on GNOME, whose lock screen nothing
  else tells. The RemoteDesktop portal, the ei protocol and uinput stay on Linux.
- **A gateway as the hub.** OPNsense and pfSense are what OpenWrt is on other routers: always
  on, with the public address. They reuse the OpenWrt work: mDNS and the member port only on
  the inside interfaces, the hub's port on the WAN only while it is the hub, no root or admin
  keys.

The protection is the same as on Linux: the service's own limit to the local network until
sync over the internet is on, member TLS, and the tunnel over the internet.

## 8. Crosscutting concepts

Concepts every part applies: security, where keys live, secrets from password managers,
and the limits.

### Security

The full threat model, with the adversaries, the trust boundaries and the code behind each
defence, is in [threat-model.md](threat-model.md). In short:

| Threat                                                         | Measure                                                                    |
|----------------------------------------------------------------|----------------------------------------------------------------------------|
| Someone on the local network reads the traffic                  | TLS 1.3 everywhere                                                         |
| Someone guesses or intercepts the pairing code of a computer   | CPace inside TLS: one online guess per attempt, at most three per pairing window, no offline attack; the joining device spends the code on one attempt, and never takes it from the command line |
| A device impersonates a member                                 | mutual TLS by member keys; members and phones dial discovered addresses and take the peer only when the records name its key, so an impostor gets no text |
| A device is lost or stolen                                     | `cbb remove` or "Remove" in the apps: a removal record that every member and the hub obey at once; any admin freezes or removes a stolen admin; the recovery key replaces a lost root without pairing anything again ([if a device is lost](guide/lost-device.md)) |
| A member is compromised                                        | it can read the group clipboard, by design. No device changes its system trust for the group |
| A bug in the network code                                      | memory-safe language; the service runs as an unprivileged user in a systemd sandbox (`NoNewPrivileges`, `ProtectSystem=strict`, `ProtectHome`, `PrivateDevices`, no capabilities, restricted address families and system calls) |
| A local user abuses the console helper                         | the helper listens on nothing; the control socket admits only root and the `cbb` group; single-line injection by default with control characters removed |
| Requests over the internet                         | the service accepts connections only from private, unique-local and link-local addresses, checked in the program and by systemd; over the internet only through the group's WireGuard tunnel, whose port drops every packet without a key from the group's records |
| Someone copies a computer's keys                               | the identity and tunnel files are readable only by the service; whoever copies them can act as that device until it is removed, so removing it makes every member and the hub refuse it at once. A Linux computer with a TPM keeps its member, admin and tunnel keys there, a Windows PC with a TPM and a Mac with a Secure Enclave their member and admin keys; every device shows where its keys are ([roadmap.md](roadmap.md#device-keys-in-hardware)) |
| Someone on the internet reads or traces the traffic           | the member TLS inside the group's own WireGuard tunnel, a preshared key per client, frames padded to a fixed grid of sizes; clients talk only to the hub; the project's forwarder holds no keys and passes each packet only to its own group's hub |
| An admin orders a paste on a member                           | on from the join, Enter and root consoles too, and the target's user turns each off (D-152); any admin turns it off everywhere; only admins send; the command is signed and expires in 30 seconds, and the target checks the signature, the removals and a replay cache; control characters removed; a notification and a log on the target; a rate limit; a phone signs only behind Face ID or the fingerprint; a stolen admin is frozen and removed by any other admin (see "Who may remove an admin") |
| A compromised dependency or build                              | few dependencies, `govulncheck` and OSV-Scanner, actions pinned to commit SHAs, release builds in CI with checksums and build provenance |

### Device keys in hardware

The phones keep their keys in the Secure Enclave or the Android Keystore. A Linux computer
or a Windows PC with a TPM 2.0 keeps its new member, admin and tunnel keys there
(`internal/tpmkey`, `CBB_TPM=off` turns it off; Windows through its TPM Base Services, under
the storage root key Windows keeps at 0x81000001, since Windows holds the owner hierarchy's
password). A Mac with a Secure Enclave keeps its member, admin and server keys there
(`member/src/sekey.rs`), while its tunnel key stays in a file. Intel Macs without the T2 chip,
computers without a TPM and small devices keep them in files readable only by the
service. The rest of the plan is in [roadmap.md](roadmap.md#device-keys-in-hardware)
(D-44, D-47).

### Passwords

- Automatic sync skips items marked as secret: the macOS and Windows formats above, and on
  Linux the presence of the `x-kde-passwordManagerHint` type, whatever its value.
- Received secrets are written with the same marks Connect Beyond Borders reads: the
  `x-kde-passwordManagerHint` type on Linux and the macOS types above, so clipboard managers
  skip them.
- Some desktops and clipboard managers keep a copy of the last clipboard text and offer it
  again without the mark. The engine remembers secret texts, including the marked items it
  skipped, and such an offer makes no event (see the sync model).
- Explicit actions may carry a secret: "send even if secret" on the Mac and the console
  paste.
- A phone sends a marked copy as a secret when the person sends it: the iPhone reads
  `org.nspasteboard.ConcealedType`, Android `android.content.extra.IS_SENSITIVE`, and Aurora
  OS the `x-kde-passwordManagerHint` type. HarmonyOS's pasteboard has no such mark, so its
  copies go as ordinary ones. Secret events are kept only in memory and
  expire after their own lifetime (the group's, 60 seconds by default), judged by the event's age. When a secret that a connector
  wrote expires, the connector gives up the clipboard, so the desktop does not keep it.
- Secrets stay out of swap where the system allows it: on Linux the service's unit sets
  `MemorySwapMax=0`, and macOS encrypts its swap. Windows does not encrypt its page file by
  default, so there a secret in the service's memory may reach it. The desktop's
  own clipboard, which holds a received secret until it expires, is outside the service.
- Only root and members of the `cbb` group receive secrets through the control socket.

### Limits

- Text: UTF-8, up to 1 MiB per item.
- Images and files: up to 100 MiB per copy on the local network and 25 MiB over the internet by default,
  set on each device up to 1 GiB (see "Images and files").

Every limit, timeout and lifetime is listed in [limits and lifetimes](reference/limits.md).

## 9. Architecture decisions

Every decision has a number and a row in [decisions.md](decisions/README.md), with its status;
the sections above cite them as (D-N).

## 10. Quality requirements

How the quality goals are checked:

| Goal | Scenario | How it is checked |
|---|---|---|
| Security | a device outside the group, or a removed one, tries to read or send a copy | the core's and `cbb`'s tests of the TLS peer checks and the records, the e2e tests; the bench's security cases, which block a release |
| Security | a pairing code is guessed | the pairing tests: three failed attempts close the window |
| Privacy | a forwarder or relay is run by someone else | tests that the servers keep no group files and write no logs of groups (`nolog` tests) |
| Reliability | a member, the hub or a server goes down | the bench's `faults` suite; the e2e tests of rejoining |
| Ease | a copy on one device | the bench: it arrives on every other within 10 s |
| Portability | the same group from every implementation | the interop vectors and the cross tests in CI; the ESP32 builds and its self-test in QEMU |

The test levels and the CI jobs are in [CONTRIBUTING.md](../CONTRIBUTING.md#development);
the cases on real devices in the [test bench](maintainers/testbench.md).

## 11. Risks and technical debt

What is not proven yet: the questions below need real devices, and the lists of what has
not run on a real device are in the [README](../README.md#status) and
[platform parity](parity.md).

### Open questions

These need experiments on real devices; CI cannot answer them. Each says what is known and
which case of the test bench ([testbench.md](maintainers/testbench.md)) answers it.

- Does the Mac see a Universal Clipboard item from the iPhone (the change counter moves)
  without a paste on the Mac, and which types does the item carry? The agent relies on
  both. Needs an iPhone signed in to the Mac's Apple account, not the app (bench case P15).
- Does reading the pasteboard types trigger the macOS pasteboard privacy alert, and is the
  alert enforced by default on macOS 27.2 and later? The bench's Mac runs 27.0, where the
  alert can be turned on by hand; the default waits for 27.2 (P23).
- On GNOME with on-demand XWayland: do copies in native Wayland apps reach the connector
  promptly, and do its writes become the Wayland selection without focus? The bench's
  GNOME session on the Steam Deck syncs through XWayland, but its own clipboard tool is an
  X11 client too, so native Wayland apps and a session where XWayland has not started yet
  remain to be tried (P24).
- Does the macOS application firewall filter the mDNS answers that reach the service's own
  socket on UDP 5353 (it is not mDNSResponder)? The installer lists the service in the
  firewall; what remains is the mode "Block all incoming connections", which lets only
  the system's services through and ignores that list (P26).
- The console helper (`cbb paste-helper console`): does its injection work in `sudo` and in
  vim on Ubuntu and Raspberry Pi OS, and does it refuse at an agetty login prompt? The
  double-tap trigger (roadmap item 10) is not built; its latency and CPU on a Pi Zero W
  remain to be measured.
- Images and files: which applications on each system
  paste images and file lists that another program wrote (Android keyboards and apps,
  Windows Explorer with `CF_HDROP` from the agent, iOS apps)?

## 12. Glossary

The terms are in the [glossary](reference/glossary.md).
