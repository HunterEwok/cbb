<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# The core's entry point

For engineers and anyone binding the Rust core into another program. This page specifies the
byte-in/byte-out JSON API (`cbb_core::api`, `core/src/api.rs`), the C bindings exported by `ffi/`
(`ffi/include/cbb_core.h`), the operations of the computer's control socket, and the Rust entry
points that drivers call directly.

For the texts and files the core reads, see [Protocol](protocol.md); for what devices say to each
other, [On the bus](bus.md); for system architecture, [Design](design.md).

## Requests and answers

`cbb_core::api::call` takes a UTF-8 JSON object of at most 8 MiB (`MAX_REQUEST`):

```json
{"abi": 1, "op": "version"}
```

| Field | Type | Meaning |
|---|---|---|
| `abi` | integer | Version of the request and answer schemas (`1`). The core rejects any other version. |
| `op` | string | Operation name from [Operations](#operations). |
| `args` | object | Arguments for the operation. Omit when the operation takes no arguments. |

Every call returns canonical JSON in one of two shapes:

- Success: `{"abi": 1, "ok": ...}` containing the operation's result.
- Error:

```json
{"abi": 1, "error": {"code": 16, "name": "signed", "message": "...", "details": "..."}}
```

`message` is a short sentence for the user. `details` lists the underlying causes, one per line,
with each cause's type when known. Programs display `details` under `message` in debug mode and
always write both to the log (see [Error messages and details](reference/errors.md)).

`call` never panics and returns a valid JSON answer for any input bytes, including malformed data.
Any breaking change to request or answer shapes increments `abi`.

### Base C functions

The `ffi/` crate builds `libcbb_ffi` and declares its C interface in `ffi/include/cbb_core.h`.
`ffi/bind.sh` builds the libraries for phone apps and host tests. The Swift kit (`apps/ios/CBBKit`)
links the header as the module `CCbbCore` (`Core.swift`), the Kotlin kit (`apps/android/kit`)
loads `libcbb_ffi` through JNA (`Core.kt`), the HarmonyOS app wraps each function in a Node-API
module (`apps/harmony/entry/src/main/cpp/napi_init.cpp`), and the Aurora OS / Sailfish OS app
calls the header directly from C++ (`apps/silica/src/core.h`). Both phone kits check `cbb_abi()`
before calling `cbb_call`.

| Function | Signature / contract |
|---|---|
| `cbb_abi` | `uint32_t cbb_abi(void)` — Returns the ABI version (`1`). |
| `cbb_call` | `uint8_t *cbb_call(const uint8_t *request, size_t len, size_t *answer_len)` — Processes `len` bytes at `request` (`NULL` with `len == 0` is an empty request) and writes the answer length to `*answer_len`. Returns `NULL` only when `answer_len` is `NULL`, or when `request` is `NULL` with `len > 0`. |
| `cbb_free` | `void cbb_free(uint8_t *answer, size_t len)` — Wipes and frees an answer buffer returned by any `cbb_*` function using its reported length. `NULL` does nothing. |
| `cbb_last_panic` | `uint8_t *cbb_last_panic(size_t *answer_len)` — Returns the error JSON (code `5`, `panic`) of the last caught panic, or `NULL` if none occurred or `answer_len` is `NULL`. Free with `cbb_free`. |
| `cbb_test_panic` | `uint8_t *cbb_test_panic(size_t *answer_len)` — Triggers an intentional panic inside the panic guard and returns code `5` (`panic`) for wrapper tests. Free with `cbb_free`. |

The app API's engine (`cbb_engine_open`, `cbb_engine_call`, `cbb_engine_close`) speaks Protobuf
instead; it is specified on [The app API](api.md), "The engine inside the app".

All C functions beside `cbb_call` and the engine's return JSON answers in the form `{"ok": ...}` or
`{"error": {"message": "...", "details": "..."}}` (without an `abi` field), except caught panics
which return the standard code `5` panic envelope.

The Go programs (`cbb-helper` and the end-to-end tests) do not link the Rust core
and keep no group state of their own. `internal/clip` holds the names and limits of copied
files, and `internal/group` the device keys in a TPM or a Secure Enclave.

### QR scanning (`cbb_qr_read`)

`cbb_qr_read(gray, width, height, stride, answer_len)` (`ffi/src/qr.rs`) decodes
QR codes from an 8-bit grayscale camera frame using `rqrr` (for platforms without a built-in QR
scanner, such as Aurora OS). `width` and `height` must be between `1` and `4096`, with
`stride >= width` and at least `stride * (height - 1) + width` readable bytes. Returns
`{"ok": {"texts": [...]}}` or `{"error": ...}`.

### QR drawing (`cbb_qr_make`)

`cbb_qr_make(text, len, answer_len)` (`ffi/src/lib.rs`) answers the QR code of
`len` bytes of UTF-8 text as `{"ok": {"modules": [...]}}`, a string of `1` (dark) and `0` per row,
error correction M, without the quiet zone; text that is not UTF-8 is an error. The Apple Watch
app draws its codes with it, since watchOS has no QR code filter.

### Typed digits (`cbb_digits_read`)

`cbb_digits_read(text, len, answer_len)` (`ffi/src/lib.rs`) answers the digits of a new device that a person typed, in
ASCII, as `{"ok": {"digits": "..."}}`: the core's own reading of them, without spaces and hyphens and in any
script that it knows. Text that is none is an error. The iPhone app finds its watch's code by them.

## The control socket's operations

A computer's control socket ([Protocol](protocol.md), section 8) takes these operations. Text and
binary payloads follow the JSON header according to `len`, and multi-message responses mark the
final message with `done`. What is about the group and its clipboard, the engine answers
([The app API](api.md), "The engine on the bus"). An operation that the bus cannot do ends
with the error `bus/not_built`, one that CBB has not written with `engine/not_written`; in no group most end
with `group/none` ([On the bus](bus.md), "Not built").

An operation that changes the group or another device goes on the admin socket, or on the control
socket once the person at the screen confirms it.

| `op` | `args` | `ok` |
|---|---|---|
| `status` | none | `{status}` (`control::Status`): `{device, group?, role, os?, peers?, version, left_old_group?, mode?, bug?, paste?, keyboard?, release?, update?, update_command?, tvs?, actions?, stop?, media?, key_level?, keys_in?, owner_key?, port?, ttl_ms?, secret_ttl_ms?, why?}`. |
| `version` | none | `{status}` with `role`, `os`, and `version` set. Works whether or not the computer is in a group. |
| `devices` | none | `{"devices"}`: this device first, then every device it has exchanged with since it started, `[{id, name, role, os, os_version, form, version, mode, muted, muted_until_ms, admin, root, online, last_seen_ms, self, listed, actions}]` (`control::Device`; empty or zero fields omitted). `root` marks the host of the bus, `actions` what this device may do to it. |
| `view` | none | `{"view": {"tiles", "online", "others", "custom", "warnings"}}`: ordered tiles and collections (`{"device"}` or `{"collection": {id, name, devices}}`), online and total peer counts, whether a custom order exists, and `warnings` matching `why` when syncing is impaired ([App specification](apps.md)). |
| `arrange` | `arrange` (`{"op": "move"|"into"|"out"|"new"|"rename"|"ungroup"|"reset", ...}`, as in `testdata/arrangement/vectors.json`) | Same as `view`, after saving the updated arrangement in `arrangement.json`. Rejects invalid edits atomically. |
| `copy` | the text as the payload, `kind` (`text`, the default, or `secret`, a hidden text), `via` (`copy`, the default, `phone`, or `universal-clipboard`) | `{}`. Sends the text to the group and writes it to this computer's clipboard. |
| `paste` | none | `{kind}` plus UTF-8 payload of the text in this computer's clipboard. Errors with `the clipboard is empty` if none is available. |
| `copy_media` | the text beside them as the payload, then the parts and their bytes ([Protocol](protocol.md), section 8) | `{}`. A text with its formatting goes to the group; images and files stay on this computer. Writes them to its clipboard. Refuses more than `max-copy`. |
| `copied_media` | the same | `{}`. A watcher's report of what somebody copied. Written nowhere. |
| `send_media` | `device`, `method`? and `enter`? (as in `paste_on`: then the device pastes them too), then the parts and their bytes as in `copy_media` | `{name}` once `device` has them all. With `moved` in the request, answers before it say how far they are: `{moved: {done, total}}`, in bytes. The `details` of an engine's error begin with [its code](reference/errors.md). |
| `files` | none | `{value, name}`: the ID of the files of other devices that wait here the longest, and who sent them; `value` is empty when there are none. A watcher that said `files` gets the same as a message. |
| `files_took` | `value` (their ID) | `{}`. They are saved: the service forgets them. |
| `paste_media` | `value`? (the ID of files that wait, in hex) | `{kind: "media"}` with the text as the payload, then each part and its bytes, then `done`. The images or files of this computer's clipboard, or those that another device sent here. |
| `watch` | `kind`, `via`, `inject` (`desktop`, `tmux`, or `console`), `paste_only`, `act`, `images`, `files`, `html` + initial clipboard payload | `{}` (without `done`), then enters the watcher stream protocol ([Protocol](protocol.md), section 8). |
| `sync` | `on` (required boolean), `for_ms` (only with `on: false`, up to 30 days; `0` or omitted for indefinite), `device` (another device, by name or ID, without `for_ms`) | The same as `muted`, or `{name}` with `device`. |
| `muted` | none | `{"standing": {sync_off, sync_off_ms, muted, muted_ms}}`: whether sync is off here, whether this device is muted, and for how long (`0` for until lifted). |
| `mute` | `device` (by name or ID, this one too), `for_ms`? (`0` or absent for indefinite) | `{name}`. That device then sends none of its own copies ([The switch](bus-group.md#the-switch)). |
| `unmute` | `device` | `{name}`. Ends the mute. |
| `paste_on` | `device`, `method`?, `enter`?, `kind`? (`text` or `secret`) + UTF-8 payload | `{name}` once `device` pasted it ([Commands](bus-group.md#commands)). Text is sanitized before it is sent. |
| `paste_receive` | `name` (`on` or `off`), `enter`?, `console`?, `no_lock_check`?, `device`?, `all`? | `{status}`. `on` saves local remote-paste settings (`no_lock_check` permits pasting when session lock status cannot be queried); `off` disables it here, or on `device` or on `all`. Admin socket only. |
| `keys` | `name` (`paste` or `enter`), `value` (user ID), `keys` (inject grant token) | `{}` when the grant matches an active `desktop` inject for that user on its first paste or permitted Enter press. Accepted only from root on the control socket (used by the uinput helper). |
| `action_set` | `actions`: single-element array `[{name, on?, command?}]` | `{status}`. Configures a preset or custom quick action locally ([Design](design.md#quick-actions)). Admin socket only. |
| `action_remove` | `name` | `{status}`. Removes a custom quick action (presets can only be turned off). Admin socket only. |
| `action_on` | `name`, `device` | `{name}` once `device` ran the action. |
| `actions_off` | `device` or `all` | `{status}`. Turns every quick action off here, or on `device` or on `all`. Admin socket only. |
| `keyboard` | `name`? (`on`, `off`, `pair`, `type`, or empty for status), `keyboard`? (`{layout?, rate?, pastes?}`) + payload for `type` | `{status}`. Manages the Linux BlueZ Bluetooth HID keyboard (`pair` stays discoverable for 2 minutes). Admin socket only. |
| `remote` | `name`? (`add`, `code`, `cancel`, `remove`, `pastes`, `type`, or empty), `address`?, `value`?, `new_name`?, `consent`?, `code`?, `device`? + payload for `type` | `{status}` with `status.tvs` (`[{name?, kind, host, pastes?, pairing?}]`). Pairs and drives Android TV / Google TV and Roku (`value: "roku"`, requires `consent`) devices on the local network. Admin socket only. |
| `new` | `consent`: the group's keys may lie in a file; `sealed`: no [owner key in the chip](bus-owner.md#an-owner-key-born-in-the-chip) | `{code}` and the payload `{sheet, qr}`: a new group with this computer as its host, which stays once `recovery_key` says so ([The owner of a group](bus-owner.md#making-a-group)). |
| `recovery_key` | `code`, `name` (`saved`, `skip`, `yubikey` with the PIN as the payload, `show`, `close`) | What the person did with the recovery key of the group `code`: `{status}`. `show` answers like `new`; `close` lets go of the group. After `recover` the names are also `key` with the recovery key as the payload, `yubikey` with the slot in `value` when the YubiKey holds several, both again for [the key of a move that is made again](bus-owner.md#when-the-new-host-is-lost-too), `leave` with the devices that do not stay in `leave`, and `yes` with the version of the list in `seq`. The answer then has a `name`: `key` (it waits for the recovery key), `list` with the payload `{version, devices: [{id, name, out?, main?}], made_ms?, from?, older?, again?}`, or `sheet` with the payload of `new`. |
| `pair` | payload: the digits or the `cbb://joiner?` line of a new device; or empty | Adds a device to the group: `{code}` and the payload as for `process`. Empty shows a code of this device, or the device that an admin forwarded. On an [admin](bus-joining.md#an-admin-carries-the-code) it sends the code to the host, and empty shows the one on its way or asks for one (`code`). |
| `join` | payload: the `cbb://pair?` line of the host, or an invitation (`cbb://join#`) with `consent`; or empty | Joins a group: `{code}` and the payload as for `process`. Empty shows this device's own code and digits. An invitation needs the person's consent to the internet. |
| `process` | `code`, `name` (`next`, `watch`, `yes`, `no`, `digits`, `close`), `seq` (the last version seen) | The person's part in the joining `code`, as `pair` or `join` answered it: `{}` and the payload `{version, state, qr?, digits?, expires_ms?, name?, main?, by?, then_alone?, kind?, store?, error?, reason?, strange?, invite?, fingerprint?}` (`control::Process`). `next` waits up to half a second for a newer version, and `watch` does so for a program that only waits for the end while another one leads the person, `yes` and `no` answer about the device `name`, `digits` shows other ones, `close` ends it. The state `closed` says that another program began a joining, and `strange` names the interfaces on networks that are none of the group's, where the code is of no use. `main` names the main device on an admin, whose states are also `code`, `waits`, `looks` and `asks`; `by` names the admin that forwarded the device. With an invitation `fingerprint` is the one that both devices show; `invite` is there only while nobody came with it. A joining nobody asks about for 30 seconds ends. |
| `invite` | `expires`? (seconds, default `3600`, maximum `86 400`) | Invites a device [on another network](bus-joining.md#from-another-network): `{code}` and the payload as for `process`, with `invite`, the text of the invitation. The host only. |
| `leave` | optional `close`, `without_closing` (bool) | `{close?}`, true when the group is closed and this device still in it. Leaves the group. On the host of a group with other devices only with `close`: it ends the group for everybody and stays in it until the next `leave`. When the key for closing is gone for good, only with `without_closing`: the others keep the group. |
| `recover` | `consent`: the group's keys may lie in a file; `sealed` as at `new` | `{code}`: makes this computer the group's host with the recovery key, which `recovery_key` gives next ([Moving the group](bus-owner.md#moving-the-group)). |
| `owner_key` | none | `{}`, and then the connection carries the requests to the owner key in this Mac's chip and their answers ([On a Mac](bus-owner.md#on-a-mac)). For `cbb agent` alone. |
| `remove` | `device` (name or device ID, case-insensitive), `leave`?: up to 7 more, which go in the same change | `{name}`, of the removed devices. The host only. |
| `rename` | `device` (name or ID), `name` (new name) | `{}`. The host only. Not built yet. |
| `make_admin` | `device` | `{name}`. The host only. |
| `take_admin` | `device` | `{name}`. The host only; the device stays in the group. |
| `admins_alone` | `on` | `{}`. The host only: whether the devices that admins add come in [without a question here](bus-owner.md#the-locks-of-the-admins). |
| `ask_again` | `device` | `{name}`. The host only: its person is asked about the next device of this admin. `rights/asks` when it is so already. |
| `group_copy` | `device`, `on` | `{name}`. The host only: whether that phone or computer [keeps a copy of the group](bus-owner.md#the-copy-of-the-group). |
| `recovery_erase` | `value`: the ID of the notice `former_recovery_key/…`; the YubiKey's PIN as the payload | `{}`. The host only: [erases a used recovery key](protocol.md#erasing-a-used-recovery-key) from the YubiKey plugged in here. |
| `key_level` | `value` (`proven` or `hardware`) | `{}`. The host only. Not written yet. |
| `ttl` | `value`: `"COPY [HIDDEN]"` durations (`1m`–`1h` for copies, `5s`–`2m` for hidden texts, `-` to keep a value) | `{}`. The host only. |
| `dismiss` | `value`: the notice's ID | `{}`. Hides a notice on this device; allowed on the control socket without admin confirmation, but for `former_recovery_key/…`, which says that the person destroyed a recovery key. |
| `network` | none | Marks the networks this computer is on as its group's ([On the bus](bus.md#finding-each-other)). |
| `away` | `name`? (none for its state; `on` with `consent`, `off` with `device`?, `server` with `link`? and `consent`) | `{status}` with `away`: sync over the internet here, and [the server of the group](bus-group.md#the-server-of-the-group), without its secret path. `server` gives the group the server that `link` names, or without one that of the project, on the main device. |
| `config` | `name`? (`max-copy` or `max-copy-away`), `value`? (size string such as `200MiB`) | `{status}` with `status.media` (`{max_copy, max_copy_away, failed?}` in bytes). Saves the setting first when `name` is given. |
| `release` | payload: JSON `{keys, channel, release}` ([Protocol](protocol.md), section 16) | `{}`. Verifies the signed release and keeps it if newer, for the other devices too ([Releases](bus-exchange.md#releases)). |
| `release_held` | none | Payload: held release JSON `{keys, channel, release}`, or error if none is held. |
| `release_file` | `value` (archive SHA-256), `part` (with `size`), followed by `data` chunks | `{}`. Keeps a verified release archive. Admin socket only. |
| `release_get` | `value` (archive SHA-256) | Streams `{part}`, raw archive chunks, and closing `{done}`. An archive that is not kept here comes from another device of the group first. |
| `release_want` | none | Payload: the archives the group's devices want from this one. Always `null`: each device gets its own. Admin socket only. |
| `bug` | none | Payload containing the filtered bug report JSON from a panic before the last restart (empty if none waits); see [Bug reports](#bug-reports). |
| `bug_allow` | payload `{"always"}` (boolean) | `{}`. Sends the pending bug report and optionally enables automatic sending. |
| `bug_cancel` | none | `{}`. Discards the pending bug report without sending. |
| `confirm` | `value` (operation name), `name`?, `device`? | `{name, value}`. On Windows, returns `kept` (within 5-minute window), `register` (no Windows Hello key registered), or `sign` with a 32-byte base64 challenge valid for 120 seconds. Returns an error on other platforms ([Protocol](protocol.md), section 8). |
| `confirm_key` | `name` (user SID), `value` (base64 PKCS #1 `RSAPublicKey`) | `{}`. Registers a Windows Hello public key for confirming admin actions. Admin socket only. |

## Operations

`cbb_core::api::call` (`core/src/api.rs` and `core/src/api/*.rs`) runs these.

| `op` | `args` | `ok` |
|---|---|---|
| `version` | none | `{"abi", "core", "source"?}`: ABI version (`1`), crate version (`cbb_core::api::VERSION`), and commit hash when `CBB_SOURCE` was set at build time (omitted otherwise). |
| `parse_body` | `kind` (`keys`, `release`, `channel`, `attest-status`, `zxnext`, or `manifest`), `body` (base64) | `{"kind", "value"}`: decoded body fields after strict validation (see [Signed bodies](#signed-bodies)). Unknown `kind` returns code `1` (`request`); invalid body returns code `16` (`signed`). |
| `release_check` | `keys`, `channel`, `release` (raw fetched file bytes, base64), `name` (channel name, default `""`), `now_ms`, `seen`? (previous state), `roots`? (`[{alg, key, name, use}]`, overrides pinned roots for tests) | `{"value", "seen"}`: verified `release.json` body and updated `Seen` state. Missing file arguments return code `1`; malformed or unverified files return code `16` (`signed`). See [Release files](#release-files). |
| `release_check_status` | `keys`, `status` (`attest-status.json`), `now_ms`, `seen`?, `roots`? | `{"value", "seen"}`: verified revocation list body and updated `Seen`. |
| `release_vapid` | `keys`, `name` (the push service's address), `now_ms`, `seen`?, `roots`? | `{"value", "seen"}`: the service's VAPID public keys out of the verified `keys.json`, each an uncompressed point in base64url without padding, and updated `Seen`. |
| `release_named` | `channel` (raw channel file bytes, base64) | `{"release"}`: version string read from the channel file without verifying signatures, so a client knows which `release.json` to fetch before calling `release_check`. Malformed input returns code `16`. |
| `new_device_key` | none | `{"pkcs8", "public"}`: new P-256 device key (base64 PKCS #8 DER and 65-byte uncompressed SEC1 point) for devices that store keys in a file. |
| `sign_digest` | `pkcs8` (base64 PKCS #8), `digest` (base64, 32 bytes) | `{"sig"}`: base64 DER ECDSA P-256 signature over `digest`. Code `1` if the key or digest length is invalid. |
| `keyboard` | `layout` (`us` or `ru`), `text`? (default `""`) | `{"reports", "untypeable", "map"}`: base64 8-byte HID boot-keyboard reports (key down, then all keys up), any characters absent from `layout` (in which case `reports` is empty), and the base64 HID report descriptor (`cbb_core::keyboard`). Unknown `layout` returns code `1`. |
| `bug_report` | `input` (`{kind ("panic"|"error"), code?, name?, message?, details?, app ("ios"|"android"|"aurora"|"harmonyos"|"mac"|"tray"|"cbb"), version, build?, os?, os_version?, model?, arch?, log?, names?, now_ms?}`), `state`? | `{"report", "fingerprint", "post", "url", "action" ("ask"|"send"|"skip"), "offer_always", "fixed_in"}`: filtered report, break fingerprint, sealed POST body (empty if the build has no robot public key), recommended UI action, whether to offer "Always allow", and any known fixing version (see [Bug reports](#bug-reports)). |
| `bug_allow` | `state`?, `always`? (default `false`) | `{"state"}`: records user consent to send a report and optionally sets automatic sending. |
| `bug_sent` | `state`?, `fingerprint`, `version`, `post`?, `ok` (bool), `fixed_in`?, `now_ms` | `{"state"}`: marks the report sent (`ok: true`) or queues it for retry (`ok: false`). |
| `bug_pending` | `state`?, `now_ms` | `{"queue": [{fingerprint, version, post, at_ms}], "state"}`: queued reports after pruning entries older than seven days. |

`cbb version` prints the embedded core version on a second line:
`rules: the Rust core <version>, abi 1, source <commit> (built in)`. Release and CI builds pass the
commit in `CBB_SOURCE`; other builds print `source unknown`.

## Error codes

Error codes and names are stable; new codes are appended to their range (`core/src/api.rs`).

| Code | Name | Meaning |
|---|---|---|
| `1` | `request` | The request is not a valid JSON object of the expected shape, or an argument is missing or invalid. |
| `2` | `abi` | The request's `abi` does not match the core's ABI (`1`). |
| `3` | `op` | The core has no operation with that name. |
| `4` | `too_large` | The request exceeds 8 MiB (`MAX_REQUEST`). |
| `5` | `panic` | A panic occurred while handling the request, and the request had no effect; `details` identifies the panic and location (see [Panics](#panics)). |
| `16` | `signed` | A signed body (release file, channel, revocation list, or manifest) failed validation or verification. |

## Panics

`core/` and `ffi/` forbid panic-inducing operations outside tests. As a defense against bugs, `ffi/`
wraps every C entry point in a panic guard (`ffi/src/guard.rs`):

- Phone libraries build with `CARGO_PROFILE_RELEASE_PANIC=unwind` (`ffi/bind.sh` and Android Gradle
  config). A panic inside any C call becomes an error JSON answer with code `5` (`panic`) and
  `details` formatted as `panic: <message> at <file>:<line>:<column> in thread <name>`.
- Functions that can only return `NULL` on failure record the same answer for `cbb_last_panic`.
- A panic on a member background thread emits a `{"type": "panic", "details": "..."}` event so the
  app can display the error and restart the member.
- `cbb_test_panic` triggers a controlled panic inside the guard so language wrappers can test error
  handling and recovery.
- On computers, `cbb` builds with `panic = "abort"`. Its panic hook writes `panic.json` before the
  process exits, and the system service manager restarts `cbb`.

## Secrets

The core wipes secrets on drop using `zeroize` (`core/src/secret.rs`) or the cryptographic crates'
own zeroizing types (`p256`, `x25519-dalek`, `hpke`, `ml-kem`, and cipher key schedules):

- CPace passwords, scalars, shared points, and derived keys.
- TLS exporter master secrets and derived keys.
- Per-copy derived keys, recovery keys and sheet input buffers, and invitation secrets.
- Secret JSON request fields (`secret`, `key`, `pkcs8`) and their base64 buffers.

No `Debug` implementation prints secret bytes (they render as `<N secret bytes>` or `<hidden>`),
and no error message includes secret material. `ffi/` copies every outgoing answer to its exact
length (zeroing any oversized `Vec` buffer) and wipes the answer buffer inside `cbb_free`.

Secrets *returned* by the core (such as generated PKCS #8 keys, sealing secrets, or opened recovery
secrets) are owned by the caller, which is responsible for storing and wiping them.

All comparisons involving secrets or authenticators run in constant time via
`cbb_core::secret::ct_eq` (backed by `subtle`) or library verification primitives: the marks and
proofs of the local network's secret, and the tokens of a server's mailboxes. Public values (key
hashes and device IDs) use ordinary equality (`==`). Timing tests in
`core/src/secret.rs` use Welch's t-test (dudect methodology) and run on demand:

```sh
cargo test -p cbb-core --release -- --ignored timing --test-threads=1
```

## Bug reports

When a panic (code `5`) or unexpected error occurs, release builds can send an encrypted,
anonymous bug report to `https://bug.cbb.tools/` (`cbb_core::bug`, `core/src/bug.rs`). Debug builds
display and log full error details without prompting to send reports.

In release mode, the app prompts: *"Oops, something broke. Sorry! Allow us to send a short report"*
with **Allow**, **Cancel**, and **Technical details** (showing the filtered report as it will be
sent). After two allowed reports, the dialog offers **Always allow** (off by default).

### The log lines

A report carries the code's own words of the lines logged last, never what was put into them.
Every line the service and the engines log is made with `said!` (`core/src/lib.rs`), which takes
a literal template and its values as `format!` does: the log on the device gets the whole line,
and `cbb_core::bug::remember` keeps the template, each value as `<...>`, among the last
`MAX_LINES`. `remember` takes only a `&'static str`, so text made at run time cannot reach a
report; `tools/repocheck` refuses a `format!` passed to a log. The engines add these lines
(`cbb_core::bug::recent`) to every report, the service's panic hook as well; an app sends none
of its own. `cannot reach {who}: {why}` goes out as `cannot reach <...>: <...>`.

### The error's text

An error's or a panic's message and details are text made at run time, so they go the same way
(`bugs::anonymous`, `member/src/bugs.rs`): each line becomes the template of the sources it was
made from (the English catalog's keys, the `en!` texts) with each value as `<...>`, or `<...>`
when no template makes it. A cause that `Error::details` writes as `message (Type: Debug)` keeps
its type when it is a path of the code, such as `std::io::error::Error`, and drops the rest. A
panic's line keeps its place in the code (`at file.rs:line:column`) and its thread's name, and its
message only as one of Rust's own panic templates (``called `Result::unwrap()` on an `Err` value:
<...>``) or a template of the sources. **Technical details** shows the text as it goes.

### Filtering and sealing

`bug_report` builds a JSON report capped at 160 KiB (`MAX_REPORT`), keeping up to 300 log lines
(`MAX_LINES`) of at most 400 bytes (`MAX_LINE`), dropping the oldest lines first to fit. Before
sealing, the filter scrubs every field and log line:

- IPv4, IPv6, and MAC addresses (including inside `key=value` tokens and URLs).
- Local network hostnames (`.local`, `.lan`, `.home`, `.box`, and similar suffixes).
- Email addresses, long numeric codes, long hex strings (device IDs and fingerprints), and
  high-entropy base64 strings (keys, secrets, and invitations).
- Values of named keys (`ssid`, `host`, `peer`, `server`, `device`, `user`, and related keys) in
  `key=value`, `key:value`, or `key: value` forms, plus addresses following any `key:` prefix.
- Non-Latin words (logs are English, so non-Latin tokens are treated as user text), usernames in
  home directory paths, and every string passed in `input.names` (case-insensitive and hyphenated
  hostname form, for example `Office PC` and `office-pc`).
- Panic messages retain only standard-library panic kinds (such as `index out of bounds` or
  `called Result::unwrap() on an Err value`) and replace custom panic messages with `"a panic"`,
  while preserving file, line, column, and thread name.

The filter is a second layer: the log lines and an error's text reach it as templates already.
Programs pass all known device names in `input.names`. Clipboard text never enters
logs.

The filtered report is sealed to `cbb_core::bug::ROBOT_KEY_B64` using `crate::seal` (HPKE with
X-Wing, HKDF-SHA256, and ChaCha20-Poly1305; associated data `cbb bug report v1`). When
`ROBOT_KEY_B64` is empty in a build, `post` is empty and `action` is `skip`.

### Posting, state, and receiver

The HTTP POST body is `{"v": 1, "fingerprint", "version", "sealed"}`, at most `MAX_POST` bytes.
The 16-hex-character `fingerprint` hashes the kind, error name, location, and first detail line
with numbers stripped so each `(fingerprint, version)` sends at most once. The receiver answers
`{"fixed_in": "..."}` from `fixed.json` when a fixing release exists. Undelivered reports stay in
`state` for up to 5 reports and 7 days (`bug_pending`).

The engines keep this state in their folder and give the apps one way to file, ask about and
post reports ([Bug reports](api.md#bug-reports)). On computers, the `panic = "abort"` hook
writes `panic.json` into the state directory; after restart the service's `engine.status`
names the waiting report (`bug`), which the apps read with `engine.bug` and answer with
`engine.bug_answer` (or the service sends it at once if **Always allow** is set).

On `cbb.tools`, nginx (`packaging/linux/nginx-bug.conf`, logging no client IP addresses, rate
limiting each IPv4 address or IPv6 `/64` to 6 requests/minute) forwards POSTs to `cbb-bug`
(`member/src/bugd.rs`, `packaging/linux/cbb-bug.service`):

- Rejects bodies larger than `2 * MAX_POST` (`413`).
- Stores at most 20 reports per `(fingerprint, version)` per day (`PER_BREAK`); extras return `503`,
  so clients keep theirs and send them later.
- Returns `503` (so clients retry later) once daily storage reaches 5000 reports (`PER_DAY`), total
  disk usage reaches 2 GiB (`MAX_TOTAL`), an IPv4 address or IPv6 `/64` reaches 100 reports/day
  (`PER_SOURCE`), or an IPv6 `/48` reaches 500 reports/day (`PER_WIDE`), tracked in memory per day
  via nginx prefix headers.
- Deletes day directories older than 30 days (`KEEP_DAYS`).
- Gives the sealed reports to the collector `cbb-digest` on a second loopback port (`-feed`),
  which opens them with the robot's secret.
- Key generation and decryption by hand: `cbb-bug keygen SECRET` creates the robot keypair;
  `cbb-bug read SECRET FOLDER...` decrypts copied reports.

## Signed bodies

`parse_body` (`core/src/api/signed.rs`) validates JSON bodies against strict signed-body
syntax and per-field schema rules ([Protocol](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), sections 7 and 16): `keys`, `release`,
`channel`, `attest-status`, `zxnext`, and `manifest`. Release file bodies larger than
256 KiB (`release::MAX_BODY`) are refused. `parse_body` checks body structure only; callers verify
signatures, signers, and timestamps separately (or use `release_check*` below).

Go checks the release files with its own parser (`internal/release`), kept identical via
`testdata/interop/strict-files.json`.

## Release files

`release_check`, `release_check_status`, `release_vapid`, and `release_named`
(`core/src/api/signed.rs`) verify signed release artifacts identically to `cbb`
([Protocol](protocol.md), section 16):

- `keys.json` under the pinned root keys (embedded from `internal/release/roots/roots.pem`, or
  overridden by `roots` in tests and drills).
- Target files (`channel`, `release`, or `attest-status`) under the keys certified by
  `keys.json` for that use.
- Dual signatures (ES256 and SLH-DSA-SHA2-128s), expiration timestamps, clock bounds, and
  monotonicity against `seen`.

Callers pass raw fetched file bytes (base64) so kits never decode release envelopes themselves, and
persist the returned `seen` object for subsequent checks. Interoperability vectors in
`testdata/interop/go-release.json`, `go-release-vapid.json` and `go-release-envelopes.json` test all implementations against
the same cases.

## Rust entries for drivers

In addition to the JSON API, Rust drivers (`member/` and `ffi/`) call these `cbb_core` items
directly:

| Entry | Purpose | Callers |
|---|---|---|
| `sheet::text`, `sheet::qr` | Formats a recovery sheet's 4-line text and QR text from the seed of the recovery key and its mark ([Protocol](protocol.md), section 9). | `engine/src/cpb/process.rs` |
| `sheet::read` | Parses typed or scanned recovery input (at most `sheet::MAX_INPUT`, 512 characters) into `sheet::Read` or a `sheet::Reason` with `.message()`. | `engine/src/cpb/moving.rs` |
| `sheet::yubikey::seal`, `open`, `read`, `is_ours`, `ecdh`, `container`, `read_container`, `is_tag` | Encodes, seals and opens the recovery secret on a YubiKey with the card's key (card I/O stays in the caller). | `member/src/piv/recovery.rs`, `ffi/src/piv.rs` |
| `cbor` | Reads and writes the one CBOR profile of CBB ([Protocol](protocol.md#conventions)). | `core/src/bus/message.rs` |
