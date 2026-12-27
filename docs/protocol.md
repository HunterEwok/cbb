<!-- SPDX-License-Identifier: CC-BY-4.0 -->
# Connect Beyond Borders protocol

The text of this document is under the
[Creative Commons Attribution 4.0 license](https://creativecommons.org/licenses/by/4.0/).
You may implement the protocol in your own code under any license. The code of this
repository stays under the GNU AGPL v3.0 only ([LICENSE](../LICENSE)).

This document specifies what Connect Beyond Borders adds around the
[Ciphered Private Bus](bus.md): the texts and files that people, servers and the programs of one
computer read, so that another implementation can interoperate with them. What two devices say to
each other is on [On the bus](bus.md). [design.md](design.md) explains why things are the way they
are; the threats they answer are in the [threat model](threat-model.md).

**Status.** Preliminary: 0.7 may change any part of it. The registries (section 19) list
every name in use. Where the Rust core and this document differ, the difference is a bug in one of
them. A section whose subject is the bus's now, or is not written yet, says so in a line and links the
[protocol of release 0.6](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md).

### Contents

- [1. Identifiers, names and ports](#1-identifiers-names-and-ports)
- [2. Keys](#2-keys)
- [3. Discovery (mDNS)](#3-discovery-mdns)
- [4. Member protocol](#4-member-protocol)
- [5. Sync semantics](#5-sync-semantics)
- [6. Pairing a computer](#6-pairing-a-computer)
- [7. The join QR code](#7-the-join-qr-code)
- [8. Local control socket](#8-local-control-socket)
- [9. The recovery key](#9-the-recovery-key)
- [10. Records](#10-records)
- [11. VLESS](#11-vless)
- [12. Remote invitations](#12-remote-invitations)
- [13. The forwarder](#13-the-forwarder)
- [14. The blind relay](#14-the-blind-relay)
- [15. Commands](#15-commands)
- [16. Signed releases](#16-signed-releases)
- [17. Key stores](#17-key-stores)
- [18. Server credentials](#18-server-credentials)
- [19. Registries](#19-registries)
- [20. Security considerations](#20-security-considerations)

### Conventions

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT", "SHOULD", "SHOULD NOT",
"RECOMMENDED", "NOT RECOMMENDED", "MAY", and "OPTIONAL" in this document are to be
interpreted as described in BCP 14 ([RFC 2119](https://www.rfc-editor.org/rfc/rfc2119),
[RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)) when, and only when, they appear in all
capitals, as shown here. They mark what an implementation has to do to interoperate and to
keep the group safe. Sentences in the plain present tense describe what the code in this
repository does; another implementation may do it differently where nothing marked with
these words depends on it.

- **CBOR.** Every message between devices is one CBOR data item
  ([RFC 8949](https://www.rfc-editor.org/rfc/rfc8949)) in one profile, which one reader in the core
  implements for every platform (`cbb_core::cbor`). Each rule has a name, which the vectors
  (`testdata/cbor/vectors.json`) cite:
  - `cbor/negative`, `cbor/tag`, `cbor/simple`: major types 0 (unsigned integer), 2 (bytes), 3
    (text), 4 (array) and 5 (map) only. There are no negative integers, no tags, no floats, and
    no `false`, `true`, `null`, `undefined` or other simple values. A flag is the integer `1`,
    present only when set.
  - `cbor/indefinite`, `cbor/reserved`: definite lengths only; additional information 28 to 31
    is refused.
  - `cbor/shortest`: every integer, length and count in its shortest form (RFC 8949, section
    4.2.1).
  - `cbor/int-range`: integers from 0 to `cbor::MAX_INT` (9223372036854775807), so that
    Go, Kotlin and Swift hold them in a signed 64-bit integer.
  - `cbor/map-key`: map keys are unsigned integers from 0 to 65535, nothing else.
  - `cbor/map-order`: map keys strictly increasing, so no key twice. For integers in shortest
    form this is the bytewise order of RFC 8949's deterministic encoding.
  - `cbor/utf8`: text is UTF-8 as RFC 3629 has it: no overlong forms, no surrogates, nothing
    above U+10FFFF. Control characters are each field's matter.
  - `cbor/depth`: arrays and maps nest at most `cbor::MAX_DEPTH` (8) deep: an item
    inside 8 containers is the deepest.
  - `cbor/count`: an array or map holds at most `cbor::MAX_COUNT` (65535) elements, and
    one document at most `cbor::MAX_ITEMS` (65536) items in all, however they are spread
    over its containers, so that what a reader holds of a document is bounded by that count and
    not by its bytes; a field's row is usually stricter.
  - `cbor/trailing`, `cbor/truncated`: the bytes are exactly one item, with nothing after it and
    nothing cut. Every kind refuses trailing bytes this way.

  With these rules every value has exactly one encoding, so a reader that checks them knows
  that encoding what it read gives the bytes it got, without encoding again to compare. Writers
  sort map keys by number.
- **Time.** Times on the wire are Unix milliseconds (`_ms`), and durations integer
  milliseconds, unless a field says otherwise. Local durations (ages, windows, timeouts) are
  measured on a clock that counts the time the machine sleeps and does not jump when the
  wall clock is set (`CLOCK_BOOTTIME` on Linux, `CLOCK_MONOTONIC` on macOS; package
  `uptime`); an implementation SHOULD do the same.
- **Source.** Each section names the code that implements it, so that a reader can check a
  detail there.

#### JSON and text

The signed release files and entry points (section 16), the local control socket (section 8)
and the manifest of images or files a watcher hands the service are JSON, read by these rules;
so are the texts a person or a server reads (a link, a pin).

- **JSON.** [RFC 8259](https://www.rfc-editor.org/rfc/rfc8259) objects. A receiver MUST
  ignore fields it does not know, unless a section says otherwise.
- **Bytes.** Byte strings, in JSON and in the texts of this document (a QR code, a pin), are standard base64 with padding in its one form
  ([RFC 4648](https://www.rfc-editor.org/rfc/rfc4648), section 4; Go's encoding of
  `[]byte`): no line breaks, no base64url, the padding there, zero bits after the last
  byte. In a URL's query each `+`, `/` and `=` is percent-encoded, and a reader decodes only
  percent escapes, never a `+` as a space. Two kinds of value are in lowercase hex: the
  identifiers in text (device IDs, copy IDs), which compare as
  strings; and the SHA-256 of a file (release files, Docker digests), which `sha256sum`
  prints.
- **Fingerprints.** A server's TLS key has one fingerprint, its pin: SHA-256 over its
  SubjectPublicKeyInfo (DER), in standard base64.
- **Signed bodies.** The body of a release file (section 16) is signed as bytes and passed on
  unchanged, so every member MUST read it alike; a manifest in JSON is read by the same rules,
  although nobody signs it. A receiver MUST refuse a body that breaks any of these rules,
  before it reads a field, and so MUST a signer's own code before it signs. Each rule has a
  name, which the vectors cite:
  - `form/object`: the body is one JSON object in UTF-8, with nothing but whitespace (space,
    tab, CR, LF; not a form feed) around it; no byte order mark, no comma after the last
    member, nothing after the object.
  - `form/utf8`: the bytes are UTF-8 as RFC 3629 has it: no overlong forms, no surrogates,
    nothing above U+10FFFF, no cut or stray continuation bytes.
  - `form/names`: every member name, at every depth, is 1 to 64 of `a`-`z`, `0`-`9` and
    `_`, written without escapes, and no object has the same name twice, even with the same
    value. Names match exactly: `Type` is not `type`.
  - `form/null`: no value is `null`, at any depth; a field that is not there is left out.
  - `form/numbers`: every number, at any depth, is an integer written as `0` or
    `-?[1-9][0-9]*`, without a fraction, an exponent or a plus sign, from -2^63 to 2^63-1;
    `-0` is not one, since some JSON readers take it for 0 and others for a float.
  - `form/strings`: a string holds no raw control character (below U+0020); its escapes are
    `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t` and `\u` with four hex digits of either case;
    a `\u` escape names a UTF-16 code unit, and a surrogate MUST be one half of a pair, the
    high half followed at once by the low half. Escaped control characters are taken here;
    a field's own row may refuse them.
  - `form/depth`: arrays and objects nest at most 16 deep below the body's object.
  - `form/unknown`: a member the body's kind does not know is ignored, whatever its value, but
    it still follows every rule above.
  - The fields every release file has are there: `v`, `type` and every field its table does not
    call optional.
  - Bytes are standard base64 with padding in its one form: decoding and encoding again
    gives the same string (no line breaks, no missing padding, no base64url, zero bits
    after the last byte).

  A receiver checks a body's size first (`size/releases`, 256 KiB, section 16), then these
  rules, then each field against its row, then the signature. `cbb_core::strict` implements
  them, and `testdata/interop/strict-files.json` holds a valid release file of every kind and,
  for every field, the body without it, with a value of each other JSON type, `null`, written
  twice, and its numbers or strings in each form these rules refuse, each vector with its rule
  and whether a member takes the body.

## 1. Identifiers, names and ports

| Item | Value | Source |
|------|-------|--------|
| Device ID | the bus's, in text as 32 lowercase hex characters | [On the bus](bus.md) |
| Copy ID | 16 random bytes per copy | [On the bus](bus-exchange.md#protocols) |

### Names of devices and files

A list shows a name as it is, so a character that hides, or that turns the text around it, may stand
in no name of a device: the control characters, the line and paragraph separators, the bidi controls
and marks, and the characters Unicode says to show as nothing, but for the zero-width joiner and the
variation selectors that emoji are made of (`cbb_core::names::is_hidden`).

- **A device's name** has 1 to 64 bytes and none of these characters (`names::device_ok`).
- **Files of one copy** (`names::files_ok`): no two paths may become one on a disk that ignores case
  or Unicode form, and none may lie under a path that is a file.
- **Limits**: a name of 765 bytes (`media::MAX_NAME`), a path of 16 KiB (`media::MAX_PATH`), all
  paths of a copy 2 MiB (`media::MAX_PATHS`), 10,000 parts (`media::MAX_PARTS`), 8 types of one copy
  (`media::MAX_TYPES`), 1 GiB in all (`media::MAX_MEDIA`).

## 2. Keys

The keys of the group and of its devices are the bus's ([On the bus](bus.md)). CBB has these beside
them:

| Key | Algorithm | Held by | What it does |
|---|---|---|---|
| Recovery secret | 32 random bytes | the person, on paper or a YubiKey | moves the group to another host (section 9) |
| Release keys | ES256 and SLH-DSA-SHA2-128s | the project | sign the releases (section 16) |
| Bug report key | X-Wing | the project | opens the reports ([core-api.md](core-api.md#bug-reports)) |

## 3. Discovery (mDNS)

[On the bus](bus.md#finding-each-other) has what a device announces and which places it connects to,
and [the secret](bus.md#the-local-secret) by which the devices of a group recognize each other.
Release 0.6: [its protocol, section 3](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#3-discovery-mdns).

## 4. Member protocol

The [bus](bus.md) carries what passes between two devices and proves who they are; CBB's messages
on it are in [On the bus](bus-exchange.md#protocols).
Release 0.6: [its protocol, section 4](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#4-member-protocol).

## 5. Sync semantics

Which copy is the newest, how it passes on and how long it lives: [On the
bus](bus-exchange.md#which-copy-is-current).
Release 0.6: [its protocol, section 5](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#5-sync-semantics).

## 6. Pairing a computer

A device joins through the bus ([Joining a group](bus-joining.md)).
Release 0.6: [its protocol, section 6](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#6-pairing-a-computer).

## 7. The join QR code

The codes for joining are the bus's ([Joining a group](bus-joining.md)).
Release 0.6: [its protocol, section 7](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#7-the-join-qr-code).

## 8. Local control socket

Source: the service, `member/src/control.rs`; the clients, `internal/control` and `internal/connector/connector.go`.

### Socket and permissions

| Platform | Path | Group |
|----------|------|-------|
| Linux | `/run/cbb/control.sock` | `cbb` |
| OpenWrt, FreeBSD | `/var/run/cbb/control.sock` | `cbb` |
| macOS | `/Library/Application Support/cbb/control.sock` | `_cbb` |

`CBB_SOCKET` overrides the path for clients. The socket is a Unix stream socket with
mode 0660, made in a private temporary directory and renamed into place, so only root, the
service's user and members of the group can connect; secrets travel only to them. An
implementation MUST NOT let any other local user connect, and MUST NOT listen for these
operations on a network socket. On Windows
it is `%ProgramData%\cbb\run\control.sock`, in a directory whose protected access
list lets in the system, administrators, the service's account and the group.

Next to it the service listens on the **admin socket** `admin.sock` (on Windows
`run\admin\admin.sock`, in a directory of its own, which the service makes before the control
socket's and makes again at each start unless the system, the administrators or the service owns
it), with mode 0600: only root and the
service's user (on Windows the system, administrators and the service's account) can
connect. The control socket takes only
`copy`, `paste`, `copy_media`, `copied_media`, `paste_media` (with their `part` and `data`), `config`, `status`, `version`, `devices`, `view`, `arrange`, `muted`, `dismiss`, `sync` without `device`, `release`, `release_get`, `release_held`, `entries`, `entries_get`, `keys` (from root only), `confirm`, `owner_key` (on a Mac), `bug`, `bug_allow` and `bug_cancel` (the last two from the user at the screen only), and `watch` (with
the watcher's `copied`, `clipboard`, `answer`, `reply`, `write`, `inject`, `injected`, `act` and `acted`), and every other operation only once the user at the screen
confirmed it with the system's prompt, which the service checks itself (below); the admin socket takes them
all without one, and MUST be the only other way to them. So a program of a user in the group can use the clipboard but cannot admit, remove,
rename or make admin a device, take over, or change sync over the internet. `cbb` dials the socket each operation needs.

An admin operation on the control socket carries `auth` in its `args` where the system needs
it, and the service takes it only when the confirmation holds (docs/design.md, "Confirming admin
actions"): on macOS `auth` is the base64 external form (32 bytes) of the caller's authorization,
which must hold the right `tools.cbb.admin` for 30 seconds, or for an operation confirmed
each time `tools.cbb.admin.each.` and the operation (`tools.cbb.admin.each` for one not
listed). One
confirmation covers the group's everyday changes for 30 seconds (`sync` of another device,
`mute`, `unmute`, `rename`, `remove`, `ttl`, `ask_again`, `network`,
`paste_on`, the quick actions' operations, `release_file` and `release_want`);
every other operation, such as `new`, `leave`, `take_over`, `recover`, `hand_over`,
`key_level`, `takeover_delay`, `make_admin`, `take_admin`, `group_copy`, `admins_alone`, `recovery_erase`, `pair`, `join`, `invite`, `away`, `hubs`,
`paste_receive`, `keyboard` and `remote`, is confirmed each time, and `confirm_key` only on
the admin socket. On Linux polkit
must authorize the calling process for the action of the same name each time, and the service
itself keeps an everyday change's confirmation for the user for 30 seconds; on
Windows `auth` is `CHALLENGE.SIGNATURE`, both base64, the challenge from a `confirm` request
whose `value` is the request's header as JSON (without `auth`, `seq`, `len` and `done`) and
whose `name` is the SHA-256 of its payload in hex (the service shows that action in the user's
session first): the RSASSA-PKCS1-v1_5 SHA-256 signature, by the user's registered Windows Hello
key, of `cbb confirm v3\n`, the action as the prompt names it, `\n`, the payload's SHA-256
and the challenge's 32 bytes. The action is `cbb`, the operation with `-` for `_`, then
`device`, `name`, `new_name` and `value` when set, each in double quotes, then every other field
the header carries as ` field=value` (a text in quotes, anything else as JSON), leaving out `op`,
`auth`, `seq`, `len`, `done`, `error` and `details`; in a quote `"` and `\` take a `\` before
them, and a control character or one with no width shows as `\u{HEX}`. Nothing is cut: a
request whose `device`, `name`, `new_name` or `value` is longer than 64 bytes is refused.
`mute` and `unmute` of the device itself, by the user at the screen, need no `auth` unless
another admin muted it. While the [owner key is in the chip](bus-owner.md#an-owner-key-born-in-the-chip) of a Mac, the
operations that it signs (`make_admin`, `take_admin`, `group_copy`, `admins_alone`, `remove`, `ttl` and `pair`) need no `auth`: the chip
asks the person. A refusal says
`the confirmation was cancelled` when the user cancelled the prompt, and `this computer cannot
confirm the admin action for this user, so only the administrator may run it` when nothing
confirms it.

### Framing

Each message is a JSON header on one line ending in `\n`, at most 64 KiB, followed by exactly
`len` bytes of raw payload (at most 1 MiB + 64 bytes), usually a clipboard text in UTF-8.
The header is the envelope of the core's requests (docs/core-api.md, "Requests and answers"): a
request or a watcher's message is `{"op", "args", "len", "seq"}`, an answer `{"ok", "len",
"seq", "done"}` or, failed, `{"error", "detail", "why", "seq", "done"}`, where `why` is the word of
the catalogue a device refused with (`cbb_core::wire::why`), for which `cbb` says what to turn
on there; `len`, `seq` and `why` are omitted when empty. The operations, what goes in `args`
and what comes back in `ok`, are in [core-api.md](core-api.md), "The control socket's operations". A text or other bytes travel
as the payload after the header, `len` bytes, and `done` marks the last answer to a request. A client
reads an answer as op `reply`; `copy_media`, `copied_media` and `release_file` send their
parts as `part` messages and their bytes as `data` messages, and `paste_media` and
`release_get` answer the same way.

A connection carries one request: the service reads the first message and dispatches on
`op`; an unknown `op` fails. An answer has no `op`. A failure is
`{"error":"...","done":true}`.

A connection whose first byte is 0, which no JSON header begins with, speaks the app API
instead: length-prefixed Protobuf frames, only from CBB's own programs (docs/api.md, "The
engine in the service").

### Watcher protocol

A desktop connector or the Mac's pasteboard agent keeps a `watch` connection open.

- The watch request's payload is recorded as the member's own clipboard text without making
  an event. If a write was pending (decided while no watcher was connected) and is still the
  member's own text, the watcher gets that write instead.
- Watcher to service, any number, no answers:
  - `copied` (payload, `kind`, `via`): the clipboard changed; the service decides whether it is
    a copy. A watcher reports `via` `universal-clipboard` for items that came
    through Universal Clipboard.
  - `clipboard` (payload, `kind`): what the clipboard holds, without a change; used for items
    that a password manager marked (`kind` `secret`), which the service remembers as secrets.
    The Go connector sends marked items only this way, never as `copied`.
- Service to watcher: `write` (payload, `kind`, `via`, `seq`, and for a secret `ttl_ms`).
  `seq` grows with every write the service decides on (starting at 1 per service run); the
  service sends each write to every connected watcher, dropping the oldest queued write for
  one that falls 16 behind. A watcher MUST ignore a write whose `seq` is not greater than the
  last one it applied. `ttl_ms` is the secret's remaining lifetime (its own `ttl`, 60 s by default, minus its
  age, at least 1 ms); the Go connector uses 60 s when it is missing and gives up the clipboard when
  it expires. A watcher writes a secret with the platform's password-manager marks.
- A copy of images or files: a watcher whose watch request set `images` (for a copy with an
  image) or `files` (for a copy of files and folders) gets a
  `write` with `kind` `media` whose payload is the plain-text alternative. It fetches the
  parts with `paste_media` on a connection of its own, which gets them from another device when
  they are not here, and writes the image (with the text
  next to it) into the clipboard, or saves the files in a new folder of its own and puts
  their paths there, or writes the text alone when the fetch fails. Other watchers get the
  plain-text alternative as a `text` write when there is one, and nothing otherwise. A
  watcher reports a copied image or copied files with `copied_media` on a connection of its
  own (one `png` or `jpeg` part with the text as the payload, or the files and folders as
  `cbb copy` sends them, without a text), never as `copied`; a clipboard that holds a text
  and an image is reported as text, and one that holds files as the files. A newer copy
  stops a report or a fetch still running.
- Service to watcher, for a quick action, only to a watcher whose watch request
  set `act`: `act` (`seq`, `name`, the action, and for an action of the user's own
  `command`, its program by full path and its arguments, as the device's user set them).
  The watcher runs it in its session, a `command` without a shell and for at most 15 s, and
  answers `acted` with the same `seq`, as `injected` below: no `error` when it did, or
  `error` (and `detail`), with `refused` when it would not. On a Mac and on Windows the
  service's own user has no right to lock, sleep or shut down, so the service hands the
  presets to the agent of the user signed in, waiting up to 20 s; on Linux it asks logind
  itself.
- Service to watcher, for remote paste, only to a watcher whose watch request named an
  `inject` target: `inject` (payload, `seq`, `method`, `enter`, `kind`, `name`, the
  sender's device name, and for a `desktop` watcher `keys`, the grant for the uinput
  helper; `cbb` without its helper gives no grant, so a desktop connector that types through the
  uinput helper refuses its pastes). The watcher checks
  that its session is active and not locked, puts the text in, presses Enter when `enter`
  is set, clears the clipboard after a `secret`, shows a notification with the sender, and
  answers `injected` with the same `seq`: no `error` when it did, or `error` (and `detail`),
  with `refused` when it would not (a locked session, an administrator's window, a missing
  permission) rather than could not, and then `why`, the word of the catalogue the refusal
  is (`locked`, `no_target`, `enter_off`, `app_closed`; [error reference](reference/errors.md),
  "Refused commands"), which the service passes on to the sender, or none when no word fits. An `inject` of `kind` `media` goes only to a `desktop`
  watcher whose watch request set `images`, `files` (or `html`) for what the copy holds; its
  payload is the copy's event ID, which the watcher fetches with `paste_media` and `value`
  on a connection of its own, writes into its clipboard as it writes a copy, and pastes with
  the paste keys alone; the service waits 8 s for it, after the copy arrived. The service waits 5 s for it, and 5 ms more for each
  byte it types. A watcher whose target is `tmux` or `console`, or whose watch request
  set `paste_only`, holds no clipboard: the service sends it no `write` and takes no report
  from it. On a Mac only the app pastes (a `desktop` watcher with `paste_only`): macOS lets
  an app press keys once its user allowed it in Accessibility, and the service and its
  pasteboard agent are not apps; without it the member refuses with a reason that says so. `status` shows the
  switches and the targets of the connected watchers as `paste: {on, enter, console,
  no_lock_check, targets}`.
- Reports with an unknown `kind` or `via`, and other `op`s, are logged and ignored.
- The socket's group is for the clipboard, while a remote paste and an action go to one
  user's screen or console. So the service MUST read the user at the other end of a watcher
  that offers an `inject` target or `act` from the system (`SO_PEERCRED` on Linux,
  `LOCAL_PEERCRED` on a Mac and FreeBSD, on Windows the process at the other end, from
  `SIO_AF_UNIX_GETPEERPID`, with its user and session: opened when the connection is accepted
  and held while it lives, so that its ID names no other process, and trusted only while it
  runs and the socket still names it) and hand it a paste or an action only
  when that user may take it: root and the service's own user (on Windows the system and
  the service's account) take every target, and `console` only they; `desktop` and `act` go
  to the user of an active session (on Linux and FreeBSD an active graphical logind session
  of the user's own, X11 or Wayland, on a seat or not remote, so that a user signed in over
  SSH alone takes none, even with a session type set by hand; the
  owner of `/dev/console` on a Mac; an active Windows session), and `tmux` to a user with a
  session (logind's, active or online, which counts one over SSH; never the user's service
  manager or a greeter). A watcher whose user the system does not name gets
  none. Where the system does not tell who is at the screen (Linux or FreeBSD without
  logind), a paste goes to any target, but a `secret` to none, and the member refuses it
  with a reason that says so. `cbb` checks its `tmux`, `console` and `desktop`
  watchers the same way.
- A watcher MUST check right before it injects keys that its session is active and not
  locked, and refuse otherwise; a watcher MUST NOT run an action's `command` through a
  shell.

## 9. The recovery key

The group's recovery key moves the group to another host ([On the bus](bus.md)). A person keeps
its 32-byte secret on paper or on a YubiKey.

### The recovery sheet

Source: `core/src/sheet.rs`. The recovery sheet holds the group's recovery secret on paper, as
text a person types and as a QR code, each with its version. The secret is 32 random bytes. The
sheet derives no key from it.

**The text, version 1.** The text is Crockford's base32 (`0123456789ABCDEFGHJKMNPQRSTVWXYZ`). It
is read in its canonical form: upper case, `I` and `L` read as `1`, `O` as `0`, and spaces,
line ends and hyphens dropped. Every check is over that form, and an input longer than
`sheet::MAX_INPUT` (512) characters is no sheet. A sheet has 56 data characters:

- the version, `1`;
- the secret, 52 characters, the last 4 bits zero;
- a whole-sheet check, 3 characters: the first 15 bits of SHA-256(`cbb recovery sheet v1 whole`
  ‖ 0x00 ‖ the version character ‖ the secret).

It is written as 4 lines of 4 groups of 4, 64 characters. Each line of 16
characters is 14 data characters and 2 check characters: the first 10
bits of SHA-256(`cbb recovery sheet v1` ‖ 0x00 ‖ the line number, 1 byte from 1 to 4 ‖ the
line's 14 data characters). So a reader says which line holds a mistake, and when every line
check holds but the whole check does not, that the typing has a mistake rather than that the
sheet is another group's.

A reader gives its verdicts in this order:

1. no sheet: not base32, or characters outside the alphabet at another length;
2. a sheet of an earlier cbb: 56 characters, or 0.5's QR prefix (its group is made anew);
3. needs a newer cbb: a first character other than `1`, and nothing else of the sheet is read;
4. a character outside the alphabet in a text of 64 characters;
5. not 4 lines of 16 characters;
6. which lines fail their check;
7. padding bits that are not zero;
8. a mistake in the typing: the whole check fails.

**The QR code, version 1.** The QR code is text in QR's alphanumeric mode: `CBBR`, the version
character, then the base32 of the secret and the mark (77 characters with one zero spare
bit), 82 characters in all, read in canonical form. Another version character
means it needs a newer cbb.

**The mark** is the first 16 bytes of the SHA-256 of the text `cbb recovery key mark 1` and the public recovery
key after it. The [settings of the group](bus-group.md#the-settings-of-the-group) have it too, under the
signature of its owner. The secret is the seed of that key, ML-DSA-87. A QR code with another mark
is the sheet of another group, or an earlier one of this group.

The vectors are in `testdata/sheet/vectors.json`: sheets with their secret, mark (`group`), text and
QR code, reads and refusals.

### The recovery key on a YubiKey

Source: `core/src/sheet/yubikey.rs`; the card's commands are in `member/src/piv/recovery.rs`,
which the phones reach through the core (`cbb_piv`, [core-api.md](core-api.md)). A YubiKey 5
holds what the sheet holds: the version and the 32-byte secret. They are sealed to a P-256 key
that the card made in one of PIV's retired slots (0x82 to 0x95), which never leaves the card
and does ECDH only after the PIN and a touch.

The sealed value is `CBBR` ‖ the version (1 byte, 1) ‖ E (65 bytes, an uncompressed P-256
point) ‖ the ciphertext (49 bytes), 119 bytes in all.

- **Sealing**, on the phone, from the sheet or when the group is made. The phone draws a fresh
  key e with its point E. Z is the x coordinate of e times the card's point. K =
  HKDF-SHA256(salt E ‖ the card's point, Z, info `cbb recovery yubikey v1`, 32 bytes). The
  ciphertext is ChaCha20-Poly1305 under K, with a nonce of 12 zero bytes (K seals once), and
  associated data `cbb recovery yubikey v1` ‖ 0x00 ‖ the version byte ‖ the card's point. It seals
  the sheet's version character `1` and the secret.
- **The container.** The sealed value travels in the slot's own certificate object (`5FC10D`
  for slot 0x82 up to `5FC120` for slot 0x95; tag 70 the certificate, 71 0x00, FE empty), as
  a certificate that other PIV tools read and show: version 3, the card's point as its
  P-256 key, subject and issuer the CN `cbb recovery ` followed by the group's tag (the first
  8 bytes of the group's ID in 16 lowercase hex digits), valid from 1970 to 9999, key usage
  digital signature, and the non-critical extension
  `1.2.840.113556.1.8000.2554.16084.34999.32171.17779.49103.9600978.4690077` (cbb's own,
  made from a UUID under Microsoft's arc for such identifiers), whose value is an OCTET STRING
  of the sealed value. A throwaway key signs it and is dropped; nobody checks the signature,
  since the certificate only carries the bytes and names the group. The certificate objects
  read without the PIN, so a device finds the group's slot before asking for the PIN, and a
  card can hold the recovery keys of several groups, each in its own slot.
- **Choosing the slot.** The first slot from 0x95 down to 0x82 that holds neither a
  certificate nor a key (GET METADATA answers 6A88 for an empty slot; 6A82 is taken the same
  way). A slot that holds either is never touched, whoever put it there; a slot with a key but
  no cbb certificate (another tool's, or a seal that stopped before its last write) stays
  taken for good. When every slot is taken the card is refused ("every retired PIV slot of
  this YubiKey is in use"); a card that holds this very recovery key already is opened,
  never sealed again. The new recovery key of a move goes into another slot than the used one. Before anything is written the firmware must be 5.3 or later (GET
  VERSION). The writes go in this order: GENERATE in the slot (PIN policy always, touch
  policy always, checked by GET METADATA), then the container, read back. Sealing
  overwrites, resets and deletes nothing.
- **Opening.** The device reads the 14 certificate objects without the PIN and keeps the
  ones whose CN carries the group's tag: none is "this YubiKey holds no recovery key of
  cbb", two are refused ("two recovery keys for this group"). The slot's key must be one cbb
  asked for (P-256, made on the card, PIN and touch always) with the point the container
  names; then the PIN, and the card gives Z for E after a touch, and the device does the rest.
  The secret is checked against the group's recovery keys and serves one signing. A computer
  that opens a card without naming the group (`cbb recovery -yubikey`) takes the one cbb
  container on the one such card. On a card with several the person names the slot (`-slot`).
- **Reading.** A value that does not start with `CBBR` is not cbb's, whatever follows. A later
  version is "this YubiKey needs a newer cbb", and nothing else of it is read. cbb's prefix and
  version with bytes that do not read, or a point off the curve, is damaged. A value that does
  not open with the card's key, or opens to a secret whose K1 and K2 are not the group's
  recovery keys, is another recovery key. A card key that is not a P-256 point is not one cbb
  uses.
- **The management key.** GENERATE and PUT DATA need the card's management key. A device uses
  it as the card keeps it and never changes it: one that the PIN protects (Yubico's
  PIN-protected mode, the key in `PRINTED` 5FC109 and the flag in `ADMIN DATA` 5FFF00) after
  the PIN, quietly; the factory key, of either kind (Triple DES or AES-192), as it is; any
  other key typed by the person, three tries at most. A key derived from the PIN is refused.
  Nothing resets PIV. The YubiKey and the sheet hold the same secret: one lost or spoiled does
  no harm while the other is whole.

#### Erasing a used recovery key

cbb notes where it put a recovery key: the YubiKey's serial number, the slot, and the SHA-256 of the
slot's public key. The note lies in the [copy of the group](bus-owner.md#the-copy-of-the-group). Once the key moved
the group and is no longer needed, cbb erases that one slot and no other, after the person's yes, the PIN and
a touch:

1. The serial number, the slot and its public key must be the noted ones, and the slot must open to the
   secret that moved the group. Otherwise nothing is written.
2. An empty value takes the place of the container.
3. DELETE KEY removes the key (firmware 5.7 and later). An older YubiKey cannot do that: GENERATE puts a new
   key in its place, to which nothing was ever sealed, and the slot stays taken.

An erasure that was cut short goes on when it is called again. A recovery key that cbb read from a YubiKey without a note
of it, one that another device put there, is noted when it is read.

The vectors are in `testdata/sheet/vectors.json`, `yubikey`.

## 10. Records

The bus keeps the group: one state that the group owner signs, with every device's key and links
([On the bus](bus.md)). Admins and the group's settings are
[records of the core](bus-group.md#the-settings-of-the-group).
Release 0.6: [its protocol, section 10](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#10-records).

## 11. VLESS

Source: `core/src/vless.rs`. It carries a connection to a server inside ordinary HTTPS requests to a
website, VLESS over XHTTP. Nothing in the program uses it yet ([On the bus](bus.md#not-built)).
Release 0.6: [its protocol, section
11](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#11-tunnel-keys).

A link has these settings:

| Field | Name | Meaning |
|-------|------|---------|
| 1 | `user` | the VLESS user ID, 16 random bytes (a UUID of version 4) |
| 2 | `port` | the web server's TCP port at the server's address; absent, the endpoint's |
| 3 | `host` | the site whose name the TLS handshake carries and its certificate must carry |
| 4 | `path` | the path the web server passes, a slash and 8 to 64 of `A-Z a-z 0-9 - _`, then the user's own part |

- The user's own part of the path is the first 16 bytes of SHA-256 over `cbb group path`, a zero
  byte and the user ID, in unpadded base64url (`vless::group_path`).
- A client runs VLESS without encryption in XHTTP's `packet-up` mode (plain HTTP requests, which any
  web server and proxy passes) on `path`, with `host` as the host, over TLS with the site's
  certificate checked against the public CAs for `host`. Each request carries padding of random
  length. Each upload carries at most 32 KiB ([the servers' budget of release 0.6](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/relay-budget.md#xhttp)).
- A receiver MUST refuse settings that do not have this form.

## 12. Remote invitations

Not written yet ([On the bus](bus.md#not-built)).
Release 0.6: [its protocol, section 12](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#12-remote-invitations).

## 13. The forwarder

The [server with mailboxes](mailbox.md) of a hub takes its place ([Over a server](bus-exchange.md#over-a-server)).
Release 0.6: [its protocol, section 13](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#13-the-forwarder).

## 14. The blind relay

The [server with mailboxes](mailbox.md) of a hub takes its place ([Over a server](bus-exchange.md#over-a-server)).
Release 0.6: [its protocol, section 14](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#14-the-blind-relay).

## 15. Commands

A paste, a quick action and what one device turns off on another are messages on the bus
([Commands](bus-group.md#commands)). What a device allows on itself is in [Design](design.md#remote-paste).
Release 0.6: [its protocol, section 15](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#15-commands).

## 16. Signed releases

Every release is described by signed files, so that a program updates only to a release the
project signed, whichever server it came from (design.md, "Secure updates"). The Go
package `internal/release` and `core/` (`release.rs`) check them alike, against
`testdata/interop/go-release.json` (whose cases name their files by their index in its
`files`); the phone kits ask the core (`release_check`, core-api.md, "Release files").

### Keys

Every key below has two halves, which sign every file it signs together (see "Two
signatures"): a P-256 key and an SLH-DSA-SHA2-128s key (FIPS 205), whose signatures hold
when a quantum computer breaks P-256. Where the P-256 half lives in hardware (a YubiKey, the
Mac's Secure Enclave), the SLH-DSA half, which no such hardware holds, is a file encrypted to
that same hardware (with `age` and its plugin for the YubiKey or the Secure Enclave) and opened
only to sign; on a server, an encrypted credential of the service that signs
(signed-releases.md, "Two signatures").

- Two **root keys**, each on its own hardware key kept offline. Every program pins both,
  each by its two halves' SubjectPublicKeyInfos under its name (`internal/release/roots/roots.pem`,
  a `Name` header on each half); either one signs `keys.json`.
- **Release keys**, P-256, which `keys.json` certifies. A release key signs `release.json`
  and the channel files.
- A **status key**, P-256, which `keys.json` certifies with `use` `status`. It lives on the
  mirror of Google's revocation list and signs only `attest-status.json` (section 17,
  "Revoked attestations"), never a release.
- A **channel key**, P-256, which `keys.json` certifies with `use` `channel`. It lives on
  cbb.tools and signs only channel files, to renew them twice a week with the release they
  already name; it signs no `release.json`, so whoever takes it can at most hold a channel
  on a release the project signed, which a device that has seen a newer version refuses.
- **The project's forwarder's keys**, P-256, which `keys.json` lists with `use` `forwarder`
  and the forwarder's address as `name` (`cbb.tools:8764`). They sign nothing: a device takes
  their pins (SHA-256 of each SubjectPublicKeyInfo) as the ones it accepts from that server. A new
  key is listed beside the old one before the server changes to it, and the old one is dropped
  after.
- **The project's relay's keys**, P-256, the same with `use` `relay` and the relay's address
  as `name` (`cbb.tools:8765`).
- **The project's push service's keys**, P-256, the same with `use` `push` and the service's
  address as `name` (`cbb.tools:8767`): no pin is built in, so a device sends to the
  service only once a `keys.json` it holds lists one (`release-sign -push`).
- **The project's push service's VAPID keys**, P-256, with `use` `vapid` and the service's
  address as `name` (`cbb.tools:8767`). The service signs its posts to UnifiedPush
  distributors with one (RFC 8292), so that an endpoint a phone registered under it takes posts
  from the service only (`release-sign -vapid`).
  Several may be listed under the name while the key changes, as the pins above; a reader of
  0.6.3 or older takes two of one name for halves of one signer and refuses the file, so a
  second one is listed only once those readers are past.

### The envelope

Each file is JSON: `{"body": "...", "sigs": [{"alg": n, "key": "...", "sig": "..."}, ...]}`.
`body` is the body's exact bytes (base64), signed as they are and never re-encoded. Each of
`sigs` (1 to 8) is one signature over them: `alg` names its algorithm, `key` is SHA-256 of the
signing half's SubjectPublicKeyInfo (base64, 32 bytes), which picks the half to verify with,
and `sig` the signature (base64): for `alg` `1`, ES256, ECDSA P-256 with SHA-256, DER; for
`alg` `4`, SLH-DSA-SHA2-128s, pure, with the context `cbb release v1`, 7856 bytes. A body is
at most 256 KiB and a whole file at most 1 MiB. Every body has `v`
(`1`) and `type`, so one kind of file is never taken for another; unknown fields are ignored.
A body follows the strict form of signed bodies (Conventions), checked before its fields, and
has every field of its row: only `min_from`, `docker`, `binaries`, `use` and `source_ms` may
be left out, and `use` is never empty. Every key is a P-256 SubjectPublicKeyInfo with an
uncompressed point, and every name, version, channel, serial number and hash matches its rule
whole (a line break after it is refused). `get.sh` and `get.ps1` refuse a body they cannot
read as the programs do: a member name that is not 1 to 64 of `a`-`z`, `0`-`9` and `_`, a
`null`, a backslash, or a field they read written twice. `seq` is from 1 to 2^63-1. `cbb` reads no `attest-status.json`; the
vectors in `testdata/interop/strict-files.json` (section `releases`) test each row.

| `type` | Signed by | Fields |
|--------|-----------|--------|
| `keys` (`keys.json`) | a root key | `seq` (from 1, raised with each new file), `time_ms`, `expires_ms`, `keys`: 1 to 64 of `{alg` (from 1: `1` a P-256 half, `4` an SLH-DSA-SHA2-128s half), `key` (SubjectPublicKeyInfo, DER, base64), `name` (1-64 bytes), `use` (`release` when absent, `status`, `channel`, `forwarder`, `relay`, `push` or `vapid`)`}`, the two halves of one key under the same `name` and `use` |
| `release` (`release.json`) | a release key | `version`, `channel`, `time_ms`, `min_from` (a version, optional), `files`: 1 to 256 of `{name, size, sha256, binaries?}`, `docker` (optional `{image, digest}`) |
| `channel` (`stable.json`, ...) | a release key or a channel key | `channel`, `seq` (from 1), `time_ms`, `expires_ms`, `release` (the version), `release_sha256` (SHA-256 of that `release.json`'s body, hex) |
| `entries` (`entries.json`) | a release key or a channel key | `seq` (from 1), `time_ms`, `expires_ms`, `forwarders`: at most 16 of `{name` (the forwarder, `host:port`, each once), `vless`: at most 8 of `{transport` (`xhttp`), `server_name` (a site's name), `port` (1 to 65535), `path` (`/` and 8 to 64 of `A-Z a-z 0-9 - _`)`}}`, `relays` (optional): at most 16 of `{name` (the relay, `host:port`, each once), `endpoints` (optional): at most 8 `host:port` where it is reached now`}` |
| `zxnext` (`zxnext.json`) | a release key | `version`, `time_ms`, `files`: the ZX Spectrum Next's four, `CBB`, `CBB.OVL`, `CBB.DRV` and `cbb`, each once as `{name, size` (1 to 64 MiB)`, crc32` (8 lowercase hex digits)`, sha256}` |
| `attest-status` (`attest-status.json`) | a status key | `seq` (from 1), `time_ms`, `expires_ms`, `source_ms` (when Google last changed its list, optional), `android_revoked`: the serial numbers |

- A key of a `use` the reader does not know is in `keys.json` for newer programs and signs
  nothing for it, and so is a half of an `alg` it does not know, whatever its length; a release key signs no `attest-status.json`, a status key no release
  or channel file, a channel key nothing but channel files, and a forwarder or relay key
  nothing.

- A version is `X.Y.Z` or, for a release candidate, `X.Y.Z-rc.N`: decimal numbers of at
  most 6 digits without leading zeros (`N` from 1), compared number by number, a release
  candidate before its release; tags add the `v`.
- A channel name is 1-32 of `a-z`, `0-9` and `-`, starting with a letter.
- A file `name` is 1-128 of `A-Z a-z 0-9 . _ -`, not starting with `.` or `-`, each name
  once. `size` is its length in bytes and `sha256` its hash in lowercase hex. `binaries`, at
  most 64, are the programs inside an archive: `name`, the path inside it (`/` allowed, no
  `..`), and `sha256`.
- `docker.digest` is `sha256:` and 64 hex digits.
- A `keys`, `channel` or `entries` file lives at most 100 days (`expires_ms` after `time_ms`, by at
  most 8 640 000 000 ms), and its `time_ms` is not negative. `keys.json` is signed again every 90 days, and a channel file
  before it expires. `attest-status.json` lives at most 8 days (691 200 000 ms) and is
  signed again at least a day before it expires.
- A serial number is lowercase hex without leading zeros (`0` for zero), at most 64
  digits, as Google's list names them. `android_revoked` lists each once, shorter numbers
  first and numbers of one length in string order, which is numeric order.

### Two signatures

A reader takes a file only when the halves of one key, one `name` and `use` of the keys it
checks the file under (the pinned roots for `keys.json`), signed it with every algorithm the
reader requires: `1` and `4`, fixed in every program from 0.6, with no switch to turn either
off. A signature of an algorithm the reader does not know, or by a half it does not list, is
passed over, whatever its length; a signature of a known algorithm by a listed half that does
not verify refuses the file. So a later version can add an algorithm beside these two, and
MUST keep signing with both while readers of 0.6 are in use.

Every reader reads a file alike, in one strict form beside the body's own:

- The file is the envelope in the canonical form of signed bodies (Conventions,
  `form/canonical`), with whitespace (space, tab, line feed, carriage return) before and after
  it passed over: one object whose members are exactly `body` and `sigs`, in that order, with
  no whitespace inside, no escape, no `null`; nothing else before or after it, not even a byte
  order mark. `body` is base64 in its one form (standard alphabet, padded, no line break, no
  stray bits).
- `sigs` holds 1 to 8 objects, each with exactly `alg`, `key` and `sig`, in that order: `alg`
  an integer from 1 to 2^31 − 1 without leading zeros, `key` and `sig` base64 in its one form.
  Any other shape refuses the file, whatever its algorithm; a member of another name refuses
  it too, so a later version extends the envelope only by an algorithm, never by a member. An
  entry of that shape and an algorithm the reader does not know is passed over, and so is a
  signature longer than 16 KiB.
- A key in `keys.json` names an `alg` from 1 to 2^31 − 1. A key that signs (every use but
  `forwarder` and `relay`) is its halves under one `name` and `use`, one of each algorithm:
  two halves of one algorithm under one name and use refuse the `keys.json`, so the halves of
  two keys never count as one. A release key's `use` left out and written `"release"` are one
  use. `roots.pem` holds one half of each algorithm under each `Name`.
- An ES256 signature is DER with its S in the lower half of the curve's order; the other S,
  which verifies as well, is refused, so that each signature has one form.

A root is replaced only by a release. The programs pin the roots in their code (`roots.pem`,
read by Go and the Rust core when they are built), so no file can add a root to a device
that is running. The release that ships a new root, beside the root that stays, reaches a
0.6 device like any other release: in a `keys.json` that the remaining pinned root signed
with both of its halves. Only the program installed from that release trusts the new root.
Until then the new root signs nothing that a device takes, and neither does a lost root once
a release has dropped it. The vectors cover both cases: "a release key rotated by the second
root" (the remaining root signs alone) and "keys.json signed by a key that is not a root" (a
root that no release pins yet), with "keys.json signed by two roots, one half each" refused.
A device therefore needs one of its pinned roots, with both halves, through every release
until the new root reaches it. The two roots sit on separate YubiKeys for this reason.

`get.sh` checks the ES256 signatures always and the SLH-DSA ones where its `openssl` does
(OpenSSL 3.5 and later, tried with a key of its own first), and says which it checked;
`get.ps1` checks the ES256 ones and says that PowerShell cannot check SLH-DSA. Both pass over
a signature they do not check, and the program they install checks both from then on. Both
read the envelope by the rules above, as the programs do: they take and refuse the same
shapes of the envelope, including the other S of an ES256 signature, another DER form of
it and a ninth signature, and check every key of `keys.json`, whatever its use; what they
cannot check, they cannot refuse, so a file without its SLH-DSA signature is taken where
that signature is not checked. CI gives both every envelope of the interop vectors.

### Where the files are

A release on GitHub cannot take new files once published, while `keys.json` and the
channel files are signed again during its life. So `release.json` is a file of its release
(`releases/download/vX.Y.Z/release.json`), and the current `keys.json` and `stable.json` are
in the repository's branch `channel`, read at
`https://raw.githubusercontent.com/HunterEwok/cbb/channel/<file>`. A mirror
keeps all three at its top and each release's files under `vX.Y.Z/`. A device fetches
`keys.json` and the channel file, then the `release.json` of the version the channel file
names, and that version's files; `get.sh` and `get.ps1` install the release `stable.json`
names, not GitHub's latest, which differ for a few minutes after a release.

A release with the ZX Spectrum Next's files also carries `zxnext.json`, and a mirror keeps
it under `vX.Y.Z/`; cbb.tools serves it over plain HTTP as `zxnext/SIGNED`, the current
`keys.json` and the newest such release's `zxnext.json`, a line each. `.cbb update` hands
that to the Pi's `cbb` (`cbb next check-list`), which checks both as in steps 1 and 3 below
(the `keys.json` without a stored `seq`, the `zxnext.json` under a release key of it, its
version not below the Pi's own) and writes the four files' names, sizes, CRC-32s and
SHA-256s; the Next takes a newer `CBB` and its files only from those lines.

`cbb update` tries GitHub, then the mirror; a mirror set by hand (`cbb update -mirror`) comes
first. When neither answers, it asks its service for the release and the archive it holds (control
operations `release_held` and `release_get`). The files are checked the same way, wherever they came
from.

### The check

A device that looks for an update fetches `keys.json`, the channel file of its channel and
the `release.json` that names, and MUST take the release only when:

1. `keys.json` verifies under a pinned root key (both of its halves, as "Two signatures"), decodes as a `keys` body, has not expired,
   is not signed more than a day ahead of the device's clock (`time_ms`), and its `seq` is
   not below the highest the device has taken;
2. the channel file verifies under a release or channel key of that `keys.json`, decodes as a `channel`
   body for the device's channel, has not expired, is not signed more than a day ahead of
   the device's clock, and its `seq` is not below the highest taken under the same or an
   older `keys.json`: a `keys.json` with a higher `seq` than the one the device took its
   highest channel file under lets the channel's `seq` start again;
3. `release.json` verifies under a release key of that `keys.json`, the SHA-256 of its body
   is `release_sha256`, its `version` and `channel` are the channel file's, and its version is
   not below the highest the device has taken.

A channel file's `seq` MUST also be at most 65 536 above the highest taken, or at most
65 536 when none counts (a fresh device, or one under a newer `keys.json`), so that one file
signed with a far `seq` cannot hold a device above every file signed after it. A device whose clock reads before 2026 skips the checks of `time_ms`, as its
clock is unset. `attest-status.json` (section 17) is checked the same way as a channel file,
under its `keys.json`.

The device then MUST keep the highest `keys` and channel `seq` and version it has taken, and
the `keys` `seq` under which it took its channel file, so that nobody can give it older files
later. A file it downloads MUST have the size and
SHA-256 that `release.json` lists, and a program inside an archive the SHA-256 that its
`binaries` entry lists, before the device installs it. A device below `min_from` updates to `min_from` first.
A release key that is lost or stolen is dropped from the next `keys.json`; a device that has
taken it no longer accepts anything that key signs.

### In the group

`cbb update` hands the files it fetched and checked to the service on this computer (control
operation `release`), which checks them again, keeps them if they are newer (`release.json` in its
state directory) and says in `cbb status` and the tray app when the release is above this computer's
version. The service keeps an archive it is handed (`release_file`) when the held `release.json`
lists it with that size and hash, and deletes it once it holds a newer release.

The service has both for the other devices of its group, and takes a newer release from them
([Releases](bus-exchange.md#releases)). A device MUST check a release of another device as one of a
server. `cbb update` asks the group for the archive first, and downloads it when nobody there gives it. When no
server answers, it installs the release that the service holds.

### Entry points

The project's servers can be reached in more ways than the addresses built into the programs, and
those ways change when a network starts to block one. So the project signs their list,
`entries.json`, with a release key or the channel key, beside `keys.json` in the branch `channel`
and at the top of every mirror (`https://cbb.tools/channel/entries.json`, renewed with the channel
file); a device trusts the signature, wherever the list came from. It lists, for each server of the
project, where it is reached and its ways in over VLESS (section 11).

- A device MUST take a list only when its `keys.json` passes step 1 of the check above, and
  `entries.json` verifies under a release or channel key of that `keys.json`, decodes as an
  `entries` body, has not expired, is not signed more than a day ahead of the device's clock,
  and its `seq` is not below the highest it took under the same or an older `keys.json`, nor
  more than 65 536 above it; the floors are kept apart from the release's.
- The service keeps no list yet: `entries` and `entries_get` answer `engine/not_written`
  ([The core's entry point](core-api.md#the-control-sockets-operations)).

## 17. Key stores

Where a device keeps its keys decides what a thief with the device gets: a key in a file can be
copied and used elsewhere until the host removes the device, a key in hardware (the Secure Enclave,
the Android Keystore with StrongBox or the TEE, a TPM) signs only on that device. The parts below are
built: `internal/tpmkey`, `internal/sekey` and `internal/attest`, which `cbb-helper` runs for the
service, `member/src/tpm.rs` and `member/src/sekey.rs`, with which `cbb` uses the TPM and a Mac's
Secure Enclave itself, and `cbb_core::attest`. The service and the phones do not use them for the bus's keys, and no
device sends another its proof yet ([On the bus](bus.md#not-built)).

- **Keys in a TPM.** `cbb-helper` makes a key in the TPM 2.0 at `/dev/tpmrm0` when it may open it (the
  installer lets the service do so): an ECC P-256 signing key under the TPM's ECC storage root key
  (the TCG template, made again each time), fixed to that TPM and its parent, used without a
  password. The program keeps the key's TPM blob, its public and private parts, which loads only in
  that TPM.
- **Keys in the Secure Enclave.** On a Mac with a Secure Enclave (Apple silicon, or an Intel Mac with
  the T2 chip) it makes a P-256 signing key there that no keychain keeps, usable after the Mac's first
  unlock since it started and without the user's presence, so that a LaunchDaemon signs from boot on.
  The program keeps the enclave's encrypted copy of the key (what CryptoKit calls its
  `dataRepresentation`); only that Mac's enclave opens it.
- **Secrets sealed by a TPM**: [Keys in the TPM](tpm.md).
- **Secrets sealed by the Secure Enclave.** They are sealed to a new P-256 key in the enclave: an
  ephemeral P-256 key agrees on a secret with the enclave's key (ECDH), and AES-256-GCM, keyed with
  HKDF-SHA256 of that secret (salt the ephemeral and then the enclave's public key, uncompressed;
  info `cbb sekey seal v1`), seals the secret with a random 12-byte nonce and the info as associated
  data. The result is `{"v":1,"key":…,"eph":…,"box":…}`: the enclave key's encrypted copy, the
  ephemeral public key and the nonce followed by the sealed secret, each in base64.
- `CBB_TPM_SIMULATOR=host:port` points `cbb` and the helper at a software TPM (swtpm), for tests.
- **The attestation challenge.** A key is made with the challenge `SHA-256("cbb attest v1" ||
  field(group tag) || field(member key) || salt)`, where `field` is a two-byte big-endian length
  followed by the bytes, the group tag is 16 lowercase hex characters as ASCII, empty for a key made
  outside a group, the member key is a SubjectPublicKeyInfo, empty for the member key itself, and
  `salt` is 16 random bytes kept with the key.

### Evidence

The certificate chain of Android's Key Attestation, leaf first (`cbb_core::attest`,
`attest.CheckAndroid`). A checker MUST check that the chain leads to one of Google's attestation
roots without a revoked certificate, that every certificate but the leaf, each of which signs the one
before it, is a CA (BasicConstraints `cA`), has the `keyCertSign` key usage when it has a key usage,
and has a path length (when it has one) that allows the CAs below it, that the extension of Remote
Key Provisioning counts only on such a certificate (never on the leaf), that the leaf certifies the
device's key and carries the challenge, and reads the leaf's key description:

- a key in software: `file`;
- a key in the TEE or StrongBox that the Keystore made (the hardware-enforced `origin`, tag 702, is
  `GENERATED`) on a phone with a locked bootloader and a verified boot: `proven`, of kind
  `android-tee` or `android-strongbox` (StrongBox only when both levels of the description say it);
- a key in hardware otherwise (a key imported into the Keystore or a description without `origin`, an
  unlocked bootloader, a system signed with its own key as GrapheneOS, a boot not verified, no root of
  trust): `hardware`.

### TPM evidence

A device proves a key in its TPM in three steps (`attest.CheckTPM`):

1. **`tpm`**, from the device: the endorsement key's certificate, which the TPM's maker wrote in its
   NV (index `0x01c0000a` for the ECC P-256 EK, else `0x01c00002` for the RSA 2048 one; a TPM that
   holds neither proves nothing), any certificates between it and the maker, and TPM structures:
   `ek`, the EK's `TPM2B_PUBLIC` made from the TCG's template; `ak`, the `TPM2B_PUBLIC` of an
   attestation key the device made under its storage root key, a restricted P-256 ECDSA signing key
   fixed in the TPM; `key`, the attested key's `TPM2B_PUBLIC`; `attest`, the `TPMS_ATTEST` of
   `TPM2_Certify` of that key by the AK with the challenge as its qualifying data; and `signature`, the
   AK's `TPMT_SIGNATURE` of it.
2. **`tpm-credential`**, from the checker: it checks that the EK certificate leads to one of the TPM
   makers' certificates that releases ship (`internal/attest/tpmroots`), that `ek` is a restricted
   decryption key with the certificate's key, that `ak` is a restricted signing key made in the TPM,
   that `key` was made in the TPM, cannot leave it, and is the device's key, and that the AK signed
   with ECDSA and SHA-256 a `TPM2_Certify` of `key` with the challenge. It then encrypts 32 random
   bytes to the EK for the AK's name (`TPM2_MakeCredential`'s format).
3. **`tpm-activated`**, from the device: what `TPM2_ActivateCredential` recovered with the AK and the
   EK, which the TPM does only when both are its own.

Nothing goes to the TPM's maker: a TPM whose EK certificate is not in its NV, as Intel's and AMD's
firmware TPMs often, stays `hardware`.

### Revoked attestations

Google revokes the attestation keys of phones whose keys leaked (and suspends some for a while) in a
list at `https://android.googleapis.com/attestation/status`, which is not signed. Devices never fetch
it: a mirror on `cbb.tools` fetches it once a day, keeps the serial numbers that are revoked or
suspended, and publishes them at `https://cbb.tools/attest/` as `attest-status.json` beside
`keys.json`, signed with the status key (section 16; `tools/attest-status`). The mirror refuses a list
that drops a serial number the last one revoked until its maintainer looks.

A checker takes the list when it passes the checks of section 16. The request is the same for every
device and names none. A chain with a revoked certificate proves nothing.

## 18. Server credentials

The server with mailboxes has [its own](mailbox.md#who-may-do-what).
Release 0.6: [its protocol, section 18](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md#18-server-credentials).

## 19. Registries

Every name this document uses, in one place. A new name gets a row here in the same change that
brings it in; an old name never gets a new meaning, and a receiver ignores a name it does not know
unless its section says it refuses it. The names between devices are on
[On the bus](bus-exchange.md#protocols).

### Labels and domain separation

| String | Use | Section |
|---|---|---|
| `cbb recovery sheet v1`, `cbb recovery sheet v1 whole` | the checks of the recovery sheet's lines and of the whole | 9 |
| `cbb recovery yubikey v1` | HKDF info and associated data of the secret on a YubiKey | 9 |
| `cbb group path` | the user's own part of a VLESS path | 11 |
| `cbb release v1` | a release file's signatures | 16 |
| `cbb attest v1` | the attestation challenge's prefix | 17 |
| `cbb sekey seal v1` | a secret sealed by a Secure Enclave | 17 |
| `cbb confirm v3` | an admin action confirmed with Windows Hello | 8 |
| `cbb bug v1`, `cbb bug report v1` | a bug report's fingerprint and its seal | [core-api.md](core-api.md#bug-reports) |

### Values

| Name | Values | Section |
|---|---|---|
| Copy `kind` on the control socket | `text`, `secret`, `media` | 8 |
| Copy `via` | `copy`, `phone`, `universal-clipboard` | 8 |
| Media part `type` | `image/png`, `image/jpeg`, `image/gif`, `text/html` | 8 |
| Key store | `file`, `hardware`, `proven`; kinds `android-tee`, `android-strongbox`, `tpm` | 17 |
| Evidence | `android-key`, `tpm`, `tpm-credential`, `tpm-activated` | 17 |
| Quick action presets | `lock`, `sleep`, `reboot`, `shutdown`, `cancel-shutdown`, `restart`, `keyboard-layout` | 8 |
| Release file `type` | `keys`, `release`, `channel`, `attest-status` | 16 |
| Release key `use` | `release`, `status`, `channel`, `forwarder`, `relay`, `push`, `vapid` | 16 |

## 20. Security considerations

The threats, the defences and their code are in the [threat model](threat-model.md); this
section lists what an implementation must not get wrong, by section.

- **Who sent it** is what the bus says, never an address or a name ([On the bus](bus-exchange.md#protocols)).
- **Secrets** never go to disk, a log or a notification, and expire 60 s after the copy.
- **Remote paste and quick actions** (section 8) type into and act on a device. Their switches are
  set only on the device itself; control characters are removed; nothing is typed on a lock or login
  screen; an action's program runs without a shell and takes no argument from the network.
- **Received files**: names are cleaned (section 1) so that a copy cannot write outside its folder,
  and no link is followed or made.
- **Updates** (section 16) are taken only under the pinned root keys and never to an older
  version than the device has seen, so neither a server nor the network can hold a device
  back or give it another build.
- **Keys in files** (section 17) can be copied by whoever reads the disk.
