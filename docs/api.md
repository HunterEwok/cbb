<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The app API

For engineers who write an app's screens or an engine behind them. This page specifies the
messages between an app and its engine: the Protobuf schema in `api/proto/cbb/api/v1/`, the
Rust types generated from it (the `cbb-api` crate), and the contract vectors in
`testdata/api/vectors.json`. The core's own JSON entry point is on
[The core's entry point](core-api.md); the protocol between devices is on [Protocol](protocol.md).

## Engines

An app talks to one engine through one API. An engine is the code that answers the API; it is
named by its core and its place:

| Field | Values | Meaning |
|---|---|---|
| `core` | `0.6`, `cpb` | The core the engine runs on. |
| `place` | `service` | Inside the `cbb` service, behind its local socket. |
| | `inapp` | Inside the app's own process, through `ffi/` (sandboxed store builds, phones). |
| | `fake` | A scripted engine for tests and previews. |

The screens do not know which engine answers: they read `engine.hello` and hide what its
`capabilities` lack.

Every engine stands behind the same dispatcher (`cbb-engine`, `engine/src/lib.rs`), which:

- refuses bytes that are no `Request` (`api/decode`) and a request whose `api` is 0 or newer than
  the engine's (`api/version`);
- answers a request without a known operation, which is what an operation newer than the engine
  decodes as, with `engine/unavailable`;
- fills `api` and `errors` in the answer to `engine.hello`;
- turns a panic in the engine into an error of kind `BUG` (`engine/panic`);
- logs every error it answers with its code, kind and details.

### Capabilities

| Capability | Meaning |
|---|---|
| `media.send` | The app sends images and files. |
| `media.receive` | This device takes files of others ([Files on a phone](#files-on-a-phone)). |
| `paste.receive` | This device takes remote paste. |
| `keyboard.bluetooth` | The Linux Bluetooth keyboard. |
| `tv.remote` | TV remotes on the local network. |
| `actions.run` | This device runs quick actions. |
| `relay.serve` | This device can carry the group's traffic over the internet (never a phone). |
| `push` | Push notifications. |
| `requests` | The app sends the requests to the servers ([Over the app](mailbox-client.md#over-the-app)), since this device has no sockets. |
| `attest` | The device attests its key. |
| `recovery.card` | A YubiKey holds the recovery secret. |
| `qr.read` | The engine reads QR codes from camera frames (`host.qr_read`). |
| `admin.confirm` | The system confirms admin operations (the service engine). |
| `presence` | A key that needs the person (Face ID, a fingerprint, a PIN) confirms dangerous commands. |
| `group.create` | This device can create a group and hold it. |
| `group.admins` | The service's core: admins (`admins.*`). |

An engine inside the app adds what the host itself provides (`EngineConfig.host`: `push`,
`attest`, `recovery.card`, `presence`, `media.receive`, `requests`).

### The fake engine

`EngineConfig.fake` runs the fake engine (`engine/src/fake.rs`) through the same dispatcher, so an
app runs on it unchanged for tests, previews and screenshots. It holds a group in memory, keeps the
rules a screen depends on (who may do what, which answer a step takes), and reaches nothing outside
the process. Its clock stands at `NOW_MS`.

| `scenario` | The group |
|---|---|
| `no_group` | A new device: it joins (by any code) or creates a group. |
| `member` | A member of a group whose main device is a Mac, with a computer offline, a copy waiting and two files that another device sent. |
| `root` | The main device, with an admin Mac and a computer offline. |
| `root_key_lost` | The same, but the keys of the group owner are gone from it for good. |

Its processes follow the states of the real ones: adding a device shows a code or
takes the digits `12345678` and waits for the person's `confirm`; joining by its own code shows it with those
digits, waits for the main device and finishes; inviting shows a code, connects and waits for `confirm`; creating a group waits until the recovery sheet is `saved`; changing the main device waits
for the recovery key, for the preview's answer and until the new recovery sheet is `saved`. A step that does not wait moves on with
`process.next`, or by itself every `step_ms` when that is not 0. Operations the fake does not have
answer `engine/unavailable`.

## The engine inside the app

`ffi/` runs an engine in the app's own process (`ffi/src/engine.rs`), declared in
`ffi/include/cbb_core.h`. Its bytes are Protobuf, unlike the core's JSON functions on
[The core's entry point](core-api.md):

| Function | What it does |
|---|---|
| `cbb_engine_open(config, len, host, answer, answer_len)` | Starts the engine `config` (an encoded `EngineConfig`) asks for, writes an encoded `Response` (`done` or the error) to `answer`, and returns the engine, `NULL` when it did not start. |
| `cbb_engine_call(e, request, len, answer_len)` | Answers an encoded `Request` with an encoded `Response`. An operation that waits for the network or a person blocks, so the app calls it off its main thread. It may be a thread with little stack, as those of Swift's tasks are: the engine answers on one of its own, and calls the host's callbacks there. |
| `cbb_engine_close(e)` | Stops the engine. The pointer stays valid for the rest of the process, so a call on another thread still gets an answer (`engine/closed`). |

Every answer goes back with `cbb_free`. The host (`cbb_host`) gives the engine its callbacks,
each callable from any thread with its `ctx`, also briefly after `cbb_engine_close`:

- `owner` seals and opens the keys of the group owner with a key that serves only after the person
  confirms ([On a phone](bus-owner.md#on-a-phone)).
- `chip_make`, `chip_sign`, `chip_cancel` and `chip_keep_only` are the security chip that makes the owner key itself
  ([An owner key born in the chip](bus-owner.md#an-owner-key-born-in-the-chip)); an app whose system has none leaves them empty.
  `chip_sign` returns at once, and the app brings the signature later with `cbb_chip_signed`.
- `event` gets each encoded `Event`; `log` each log line.
- `transmit` carries APDUs to a YubiKey (`recovery.card`).
- `host.near` names the devices the app reaches now over a link of its own that wakes their
  app, beside the group's connections: on Apple's devices WatchConnectivity, an iPhone's own
  watch while the watch's app is open and a watch's own iPhone while it is in reach. Online
  means a device this one reaches now, through the group or near (`Device.near` when only the app's link reaches
  it); one that only a push would wake is offline. Each call replaces the last list.

`EngineConfig.fake` starts the fake engine. Otherwise the engine runs [on the bus](bus.md): the app
is the program around it (`ffi/src/engine/phone.rs`), which has the app's folder, its keys, the
YubiKey, the camera and the bug reports.

- `EngineConfig.dir` is the app's folder. At the first start the engine erases the group of CBB 0.6
  it finds there, unread; the app's settings beside it stay, and the app erases the keys it made for
  that group. The iPhone app keeps its folders out of the device's backups.
- The group's records are in the folder `bus` there, their key under `EngineConfig.folder_key`
  ([Records on a disk](bus.md#records-on-a-disk)). While the key store does not answer, as before the
  first unlock, the app passes an empty key: `cbb_engine_open` then gives `records/key`, and the app
  opens the engine again later.
- `engine.hello` names core `cpb` and place `inapp`, with `qr.read`, `media.send`, what the host provides, and
  `group.create` when the app gave `owner` and its keys are not in a file.
- The engine keeps its bug reports in `EngineConfig.dir` and hands their posts to the app
  ([Bug reports](#bug-reports)).

### Files on a phone

An app that has a screen for received files says `media.receive` in `EngineConfig.host`. Without that the
sender hears that this device takes no files (`command/no_files`), so none lie here unseen. Each device tells
the others whether it takes files: a screen offers to send some only where `Device.actions` has `send_files`.

- **They wait sealed** in the folder `received` of the app's folder until the person has them, also over a new
  start and after the device left its group ([Files and long texts](bus-exchange.md#files-and-long-texts)). Of a lot
  that did not come whole nothing stays: the next start removes it.
- **The app hears of a lot** by the event `clip_files_arrived`, and of all that wait by `clip.files`, which it
  asks at its start.
- **How far files are** ([How far files are](bus-exchange.md#how-far-files-are)): `clip_files_moving` and `clip.files`.
- **`clip.media`** with the ID of a lot saves its files, open, into a new folder of the app, which the app removes.
  `clip.files_took` removes the lot, once the person has the files or does not want them.
- **How large** a lot may be is `max_copy` on the local network and `max_copy_away` over the internet, 100 MiB and
  25 MiB at first. `settings.set` changes them, from 1 MiB on, and `settings.get` reads them.

| Code | When |
|---|---|
| `clip/gone` | No files wait under this ID. |
| `clip/files` | The files could not be saved: `details` has the path and the system's error. |
| `clip/too_large` | They are more than the `max` of the call. |

## The engine on the bus

`engine/src/cpb.rs` translates each operation into calls of the core's module `bus`, on a thread of its
own. The program around it implements `Place`: it answers what the bus knows nothing of, says
what this device can do, and hears when the device came into a group (`joined`), where the computers' service
turns remote paste and the quick actions on.

| Code | When |
|---|---|
| `group/none` | The operation is about a group, and this device is in none. |
| `bus/not_built` | CBB cannot do it yet: renaming a device. `details` says why. |
| `copies/kind` | `members.keep_copy` of a watch or a small device: it has no room for a copy of the group. |
| `group/unfinished` | The owner's change of the group is signed, and a record of it is not written yet: the host goes on by itself. |
| `group/root_leaves` | `group.leave` without `close` on the host while other devices are in the group: `details` names them, one a line. Also with `without_closing`, unless the engine finds the [key for closing gone](bus-group.md#when-the-key-for-closing-is-gone). |
| `group/closed` | A change of a group that is [closed](bus-group.md#closing-the-group). |
| `engine/not_written` | CBB has not written it yet on the bus: `details` names the operation. |
| `host/port` | The port for the local network does not open: `details` has the system's error. |
| `host/wire` | The connection that the app carries is over, or the device takes none now ([Over the app](bus.md#over-the-app)). |
| `move/…`, `recovery/sheet` | About [moving the group](bus-owner.md#moving-the-group). |
| `recovery/no_yubikey`, `recovery/card`, `notice/unknown` | `recovery.erase`: the key of the notice is on no YubiKey; the YubiKey refused, `details` says why; there is no such notice. |
| `group/…`, `process/…`, `owner/declined`, `host/authorize`, `recovery/card` | About [making a group](bus-owner.md#making-a-group); `group/unsigned` and `owner/declined` also when a device is removed, `owner/declined` also when the group is closed, and when the person closed the system's question of the service. Where the system has no such question, as on Linux without polkit, `host/authorize`. |
| `group/keys_in_file` | `create_group` without `keys_in_file` on a computer with no hardware for the keys: the client asks the person and opens it again ([The keys of the group owner](bus-owner.md)). |
| `owner/chip`, `owner/asking`, `owner/nobody`, `owner/other_person` | About the [owner key in the chip](bus-owner.md#making-a-group). |
| `admins/chip_key` | `group.admins_alone`: the owner key is in the chip, so [admins add no device alone](bus-owner.md#an-owner-key-born-in-the-chip). |
| `rights/admins` | The group has 16 admins already. |
| `records/older` | An earlier version of CBB made the group: it is left on every device and made anew. |
| `clip/over_limit` | A text is longer than the mailbox of a sleeping device takes: it did not go to that device. `details` has both lengths. |
| `clip/no_files` | Files for a device that only a server with a limit reaches. |
| `clip/away` | The other device went away before everything was there. |
| `records/…` | The group's saved records do not open ([Records on a disk](bus.md#records-on-a-disk)). |
| `bus/…` | An error of the bus, with its status, its rule and the place in its source in `details`. |

Every app shows `bus/not_built` and `engine/not_written` as "CBB cannot do this yet." Both have the
kind `REFUSED`, but no device refused anything.

[On the bus](bus.md#not-built) lists both. The way between the devices is [the local network](bus.md#over-the-local-network), where the engine
[finds them](bus.md#finding-each-other) itself, and [a server](bus-exchange.md#over-a-server) over the internet. An app says when it comes to the screen and leaves it
(`host.resume`, `host.pause`); one that opens a group is not on the screen until it says so. It also says when the phone
is on [another network](mailbox-client.md#another-network) (`host.network`). A host
with `EngineConfig.no_mdns`, such as the watch and the tests, names the places itself (`host.found`,
`host.lost`) and opens the port itself (`host.listen`).

In the state:

- The main device is the group's host. Its key signs the group's state, so no other device holds its
  rights.
- `group` is a short tag of the group: the first bytes of the host's ID.
- `devices.why` has the reason `host_silent` until the host answered in this session: no copy goes
  before that.
- Once an error stopped the group, every operation about it gives that error, and `devices.why` has
  the reason `broken` with it. The event `engine_bug` carries one that came while the group ran.

## The engine in the service

The `cbb` service answers the API on its own sockets, the control socket and the admin socket
(docs/protocol.md, section 8), beside the JSON requests (`member/src/service/api.rs`). A
connection whose first byte is 0 speaks the API: each message is a frame of a 4-byte big-endian
length, at most 1 MiB + 64 KiB, and that many bytes of an encoded `Request`, answered by a frame
of an encoded `Response`. A connection carries any number of requests, one at a time; after
`events.subscribe` it carries only `Event` frames, until the app hangs up.

Only CBB's own programs speak the API there (`member/src/clients.rs`). The service asks the system which program is at
the other end and takes it when it runs as root or as the service's user; on a Mac whose service is signed by a
developer team, when its code is valid and signed by the same team; on Windows, when its program file lies in the
service's own folder or in the folder `app` there, which only administrators may write, and, where the service is
signed, is validly signed by the same certificate; in an unsigned Mac build, when its program file lies in the
service's own folder, and that file and every folder above it belong to root and nobody else may write them; in a
debug build of an unsigned service (`cargo build` without `--release`), any program of a user who may reach the
socket, as on Linux, so that an app run from Xcode or Visual Studio needs no signature. The program counts only where
the system ties it to the connection and keeps other code out of it (the Mac's audit token and hardened runtime, the
folder on Windows). On Linux and the other Unix systems a program of the user may connect and then start CBB's in its
place, or start CBB's with a library of its own, so there the socket's own rules decide: every program of a user who
may reach the socket counts as CBB's ([threat model](threat-model.md), "Residual risks"). Any other program gets one
answer, `api/client` with the reason in `details`, and the connection closes. The JSON requests keep the socket's own
rules, except a `watch` that offers a paste target or quick actions: the service hands remote pastes and actions only
to a watcher that passes the same check.

Every operation passes the same checks as its JSON request: the control socket takes the admin
operations only once the person confirmed them with the system's prompt. The app asks how with
`host.admin.confirm`, giving the request; the answer says what to send again in `Request.auth`
(`none`, `kept`, `authorize` on a Mac, `process` on Linux, `register` or `sign` on Windows; see
`host.proto`). The admin socket needs none.

Its `engine.hello` names core `cpb` and place `service`, with `paste.receive`, `tv.remote`,
`actions.run`, `relay.serve`, `group.create`, `group.admins`, `keyboard.bluetooth` on Linux and
`admin.confirm` where the system confirms. Images and files go over the control socket on a
computer, so it lists neither `media.send` nor `media.receive`, and refuses their operations: it
opens no file that a program names, because it runs with other rights than the program. Pairing, joining, invitations, a
new group and a new main device are processes; their states arrive as `process` events and
through `process.next`. `devices.display_name` renames another device, as the root or an admin, in its record.

### One process in several programs

The programs of one user follow the same process (`member/src/service/processes.rs`): the window shows the question
about a new device that `cbb pair` in a terminal waits for. A process belongs to the user who opened it, whom the
system names at the other end of the connection. Another user's programs hear nothing of it and find no such process
(`process/unknown`). One that the administrator opened for a user (`cbb pair -app`) is that user's once a program of
theirs goes on with it.

- **Two IDs.** The program that opens a process gets the ID `NAME.SECRET`, each part 128 random bits. The events
  carry `NAME` alone, which the user's other programs give to `process.next`, `process.answer` and `process.close`. So
  a program knows a process of its own by the start of its ID.
- **Every state** goes to the user's subscribers, and first of all to one that subscribes later.
- **By `NAME`** a program closes the process, says no and has the device show other digits. To let a device in, or to
  open a process that `replaces` this one, it needs the person's confirmation each time, as to open one:
  `host.admin.confirm` answers for that request, with the name of the device. An owner key in the chip asks for
  it itself.
- **The end stays** for the program that opened the process, also when another one closes it then.
- **With a recovery key** (`create_group`, `change_root`) no other program follows: they hear only how the process
  ended, under a `NAME` that finds nothing.
- **The JSON requests** take only the ID that `pair`, `join` or `new` answered with.

The service files its own break when it broke and started again, and posts its reports itself
([Bug reports](#bug-reports)). `engine.status` also names the
newest signed release the group passed around when this computer runs an older one (`update`);
installing it stays `cbb update`, which the system's installer runs after the administrator's
password. When a package manager installed the computer's copy (Homebrew, winget, Docker, a
distribution package), `update_command` names that manager's command, which the app shows to
copy instead of its button.
Its `paste` is the computer's remote paste (`computer.paste_receive`), which the app's Advanced settings show.

`command.send` answers `Done` once that device did it. Anything
else is an error, whatever the command: `command/<word>` with a word of the message catalogue
([errors](reference/errors.md#refused-commands)), `command/refused` when the device gave none, and
`commands/not_done` when the command did not reach it. The app shows the advice for the word, naming
the device; `details` is the device's own reason, for the log.

## Messages

The same messages go over the service socket and through ffi. Each operation is named
`section.verb` and has its own message (`clip.send` is `ClipSend`, its answer
`ClipSendResult`).

- **`Request`** `{api, id, op}`: `api` is the client's API version (`cbb_api::API`, now 1);
  `id` comes back in the response; `op` is one operation.
- **`Response`** `{id, result}`: the operation's result, `Done` for an operation that returns
  nothing but success, or `Error`.
- **`Event`**: a copy arrived (`clip_arrived`), the app's state changed (`state_changed`),
  this device's standing changed, the group changed, a notice, the main device changed, the
  group halted, a join request, a process state, and in debug mode the engine's log and its
  bugs.

Field numbers of `Request.op` and `Response.result` are grouped by section:

| Numbers | Section | File |
|---|---|---|
| 1–19 | engine: hello, status, events, settings | `engine.proto` |
| 20–39 | clipboard | `clip.proto` |
| 40–59 | devices | `devices.proto` |
| 60–89 | group, members' rights, admins | `group.proto` |
| 90–99 | commands to devices, quick actions | `commands.proto` |
| 100–109 | over the internet | `away.proto` |
| 110–119 | processes: pairing, joining, invitations, a new group, a new main device | `process.proto` |
| 120–129 | the computer's own functions: remote paste, keyboard, TV remotes | `computer.proto` |
| 130–139 | the app's state: `state.watch`, `state.get`, `intent.cancel` | `state.proto` |
| — | the shared logic of the screens, between an app and its engine; no request of the API ([The shared screens](screens.md)) | `screen.proto` |
| 200–299 | host: what the app's platform code does for the engine; screens never call it | `host.proto` |

### Processes

A process (pairing, joining, an invitation, creating a group, changing the main device) is opened with `process.open`,
moves through `ProcessState` states sent as the event `process`, takes the person's answers with `process.answer`, and
ends `done`, `failed` or `closed`. An engine without an event stream answers `process.next`. Of a process that shows or
asks for a recovery key (`create_group`, `change_root`) the event tells only the end: the app asks `process.next` after
each answer. An event may overtake an answer: the higher `version` is the later state. Before the person joins by a remote
invitation, `process.read_invite` says whether its text is one; any device joins by an invitation. Changing the main
device shows a preview of who stays; leaving devices out (`leave_out`) shows it again, and `confirm` accepts the list with
the `version` it showed. The process then shows a new recovery key, and the change is written once that is `saved` or
skipped ([Moving the group](bus-owner.md#moving-the-group)). An answer to a `confirm` state carries that state's
`version` too, and for another one is refused with `process/stale`: a late answer never admits the next device.

[Joining](bus-joining.md) has two processes. On the new device `join` with `own_code` shows its QR code and eight
digits (`show_code`), and with `qr` it takes the code of the main device. With `invite` and the consent to the internet it
joins [from another network](bus-joining.md#from-another-network) and shows its fingerprint (`show_fingerprint`); on the main
device `invite` makes the invitation. On the main device `add_device`
with `joiner` or `digits` looks for the new device (`connecting`), and with neither shows a code of its own.
A new process may name the one that it takes the place of (`replaces`): the engine ends that one first.
One that ended already is `process/unknown`, and the app then opens a process of its own.
The one that another took the place of, whoever began that, ends `closed` with the reason `replaced`.
Then the main device is in `confirm` with the name of the device and with what it says of itself, its `kind`
and where its `key` is; a client shows both as the device's own word. The new one is in `sent_to_root` until the person answers.

- **Wrong digits** put the main device in `failed` with `join/wrong_digits` and `retry`; the person types the
  new ones in another process. The new device stays in `show_code` with `digits_error`, and the
  answer `digits` shows other ones. Only a person's press may send that answer: a client never
  sends it by itself ([why](bus-joining.md#wrong-digits)).
- **On an admin** `add_device` [sends the code to the main device](bus-joining.md#an-admin-carries-the-code). With neither
  `joiner` nor `digits` the state is `need_code`: the client takes the code from the person, asks them to confirm it, and
  opens another process that `replaces` this one. Then `carried` names the main device and the `stage`: `WAITS` (it is out of reach), `LOOKS`
  for the new device, `ASKS` its person. It ends in `done`, or in `failed` with `join/main_…` ([the codes](reference/errors.md#adding-a-device-on-an-admin)).
  A code is on its way until it ends: closing the process does not call it back, and `add_device` without a code shows it again.
- **A device an admin forwarded** is the notice `asks_to_join` on the main device. `admit_request` with its `request`
  opens a process in `confirm`, whose `accepted_by` names the admin; a client always shows it with the question. Closing the
  process is no answer, and a no ends it as `closed` with the reason `refused`. With
  `then_alone` the yes is good for the next devices of that admin too, which a client says beside the question.
- **Without a question** the main device takes in what admins bring once `admins.alone` says so and its person
  [let in the first device of that admin](bus-owner.md#the-locks-of-the-admins). `admins_alone` in the group's snapshot, `adds_alone` and
  the action `ask_again` of an admin in `devices.list` show it; `admins.ask_again` has the person asked again.
- **A host that looks for devices itself** (`EngineConfig.no_mdns`) gives the engine the addresses for the
  QR code in `addresses`, and calls `host.listen` before.

## The app's state

A screen draws one snapshot, `AppState` (`state.proto`), and computes nothing of its own. Each
field serves rows of the [app scenario](scenario.md): the group, every device, the arranged
tiles, this device's own sync, sync over the internet, what the screens need of
`engine.status`, the notices, the pending actions (`pending`), what may be pressed and why not
(`can`), this device's abilities (`capabilities`), and why copies do not
flow (`why`). It holds codes and data, never
text for the person: the apps take their words from the message catalogue by code.

`state.watch` answers the state now, and from then on every new revision comes as the event
`state_changed` with the whole state. `state.get` answers the same state for a host without the
events (a widget, the Share sheet). The clipboard's copies and the processes stay as their own
events.

One keeper (`engine/src/state.rs`) makes the state for every engine: in the app it stands in
front of the engine (`Stateful`), and the service keeps one for all its clients, so every client
sees the same revisions. It reads the engine's own answers whenever the engine says something
changed (a connection began or ended, a hello, a reach came, the link to the server
changed, the records changed, an operation ran), never on a timer, and sends a revision only when the state differs from the last one sent:

| Rule | |
|---|---|
| Revisions | `revision` grows by one with each change; changes closer than 100 ms make one revision. With nothing changing, no revision comes. |
| Epoch | `epoch` is a new random number when the engine starts and when the main device changes (MV6, MV8): pending actions end, one notice `root_changed` names the new main device and the old one (NT1), and a client draws the whole state anew. |
| Online | A device shows offline once every way to it has been gone for 5 seconds, online at once; `last_seen_ms` is 0 while it is online, and what it offers online (`Device.actions`) stays until then. |
| Internet | A change of the connection shows once it lasts a second; turning it on or off shows at once. |

### Actions that wait

An action that needs another device's answer is an intent (the scenario's "Actions that wait"):
`rename` (another device), `make_admin`, `take_admin`, `remove`, and the
commands `paste`, `action`, `mute` and `unmute`. The app calls its operation as before; while it
runs, `pending` holds it with its `stage`, `can` refuses every other action on the device with
`waiting`, and the engine refuses one with `intent/waiting` (DC15). It leaves `pending` in the revision where its outcome shows in the state.
Refused, it ends with the notice `action_refused` (`device`, `action`, `code`); without an answer
for 30 seconds, or 5 and a half minutes for a phone that a push has to wake, with `action_no_answer` (DC14). These notices close with `group.dismiss`; an app
that showed the refusal on the open card closes the notice itself (NT8). Mute and unmute show at once and go back when refused.

`intent.cancel` cancels a pending action whose `can_cancel` is true (DC20): its stage becomes
`cancelling`, the device shows as it was, and the keeper sends the reverse (the opposite action,
the name before) once the device answered and did it; when the device does not do it, nothing is
sent. The service sends the reverse as the client that cancelled, through the same gate as
any change: `host.admin.confirm` of an `intent.cancel` asks for the reverse's confirmation. Removing a device, pasting and quick actions have no
reverse. A reverse that is refused ends with the notice `cancel_refused`, and the state
shows what is true (DC21). A cancel of an action that no longer waits is refused with `intent/unknown`, and
one without a reverse with `intent/no_cancel`.

### What the host tells

`host.abilities` tells the engine what the host can do (a camera, push, whether the system lets the
app notify, a paired watch), which `capabilities` adds to what the device's own record says.
`host.entered {until_ms}` tells the engine that the person entered the app on a phone by face,
finger or passcode; until then the same check counts as human confirmation, and the state shows it
as `entered_until_ms` to every client.
`host.push {token}` says at each start of a phone's app how its system [wakes it](bus-exchange.md#waking-a-device), or without a
token that nobody may. The call waits for the service, so never on the main thread; its error says why nobody can wake the phone,
and the engine tries again by itself. Without a group, or with the internet off, the token stays in the engine.

## Errors and logs

```proto
message Error { string code = 1; Kind kind = 2; string message = 3; string details = 4; }
```

- `code` is a stable `area/rule` code, such as `rights/not_root`.
- `kind`: `REFUSED` (a rule forbids it; trying again will not help), `FAILED` (network, card,
  timeout; it may work again), `UNAVAILABLE` (this engine cannot do it), `BUG` (an unexpected
  error or a panic).
- `message` is a short English fallback; the app shows the translation of `code`.
- `details` is the cause: the original error and its chain, never keys, copies' contents or
  commands' arguments.

`engine.hello` returns the error mode in effect (`ErrorMode`): the app's own switch when it gives
one (`EngineConfig.errors`), else `CBB_DEBUG` ([Error messages and details](reference/errors.md)),
else the build. The engine always fills `details`; the mode tells the app what to show. In
**debug** the app shows `code`, `kind` and `details` under the message and logs every error it
shows; in **release** it shows the message only and logs the rest. An error of kind `BUG` is never hidden behind a
general text: release mode offers its details and a bug report.

## Bug reports

Every engine keeps the bug reports in its folder: what was sent, what the person allowed, and
the reports that wait to go again ([Bug reports](core-api.md#bug-reports) for the report
itself). The same operations serve every app:

- `engine.bug_report` files a break the app tells (`EngineBugReport`: `kind` `panic` or `error`,
  the error, the build and device, and `names` the app shows, which never leave the device). The
  engine adds its own version, system and device names and its own recent lines, each the
  template of a line without its values ([Bug reports](core-api.md#bug-reports)), builds,
  filters and seals the report, and answers `EngineBugResult`: the report as **Technical details** shows
  it, what the app does (`ask`, `send` or `skip`), whether the dialog offers **Always allow**, and
  the version that fixes this break.
- `engine.bug` gives the report that waits for the person's answer, empty when none does;
  `engine.status` says one waits (`bug`). One report waits at a time.
- `engine.bug_answer` allows it, once or always, or forgets it. An allowed report, and every
  later one once the person always allows, goes without asking.

The engine in the service files its own break when it started again and posts its reports
itself. The engine inside the app posts nothing: it tells of its own break as the `engine_bug`
event, and the app files it with `engine.bug_report`. The app then posts what
`host.bug.outbox` hands out (the URL and the sealed body of each report allowed or waiting to go
again) and tells how each went with `host.bug.sent` (whether it went, and the version the server
named as fixing it); a report that did not go waits for the next outbox, as when the network is
back. A phone app keeps its reports in an engine of its own that holds no group key, so they survive leaving a group.

## Secrets

A field that may carry a secret, such as a secret copy's text, a key, a PIN or a recovery
sheet, is marked with the option `[(cbb.api.v1.secret) = true]` (`common.proto`), named in full
because `protoc` would take a bare `(secret)` for a message's own field named `secret`. Nothing may log or show
such a field outside the place it is meant for.

## Compatibility

- A field number is never reused; a removed field is `reserved`.
- Protobuf skips an unknown field, so a field newer than the engine is dropped without an error.
  A field that changes what an operation does (a limit, a confirmation) therefore comes only with
  a new operation or a new capability in `engine.hello`.
- `uint64` carries counts, sizes and times in milliseconds; in ArkTS and TypeScript it arrives
  as a `Long`.
- A media copy's part carries a file path (`MediaPart.file`) or, for small clipboard data up to
  1 MiB, its bytes (`MediaPart.data`).

## The generated code and the checks

`api/src/v1.rs` is generated from the schema with `prost-build` and `protox` (no `protoc`
needed) and committed. `cargo test -p cbb-api` checks:

- `tests/schema.rs`: the committed code matches the schema.
- `tests/vectors.rs`: `testdata/api/vectors.json` holds the bytes of messages of every
  section; each decodes and encodes back to the same bytes, and an unknown field is skipped.
  A client in another language runs the same vectors: decode, encode, compare.

After a change to the schema:

```sh
CBB_API_WRITE=1 cargo test -p cbb-api   # write src/v1.rs and the vectors
cargo test -p cbb-api                   # check them
```

The apps' messages are generated from the same schema and committed too; CI writes each again and fails when a file differs:

| App | Written by | Where | CI job |
|---|---|---|---|
| Android | `./gradlew -p kit generateMainProtos` in `apps/android` | `apps/android/kit/src/generated` | `android` |
| Windows | `apps/windows/api/gen.sh` | `apps/windows/Core/Api` | `windowsviews` |
| iPhone, iPad, Watch, Mac | `apps/ios/CBBKit/api/gen.sh` | `apps/ios/CBBKit/Sources/CBBAPI` | `kit` |
| Aurora OS | `apps/silica/api/gen.sh` | `apps/silica/src/api` | `phonelogic` |
| HarmonyOS | `apps/harmony/api/gen.sh` | `apps/harmony/entry/src/main/ets/api`, and the part of protobuf.js that they run on in `ets/third_party/protobufjs` | `phonelogic` |

A changed vector is a changed contract: a field's number or type changed, which breaks the apps that use it.
