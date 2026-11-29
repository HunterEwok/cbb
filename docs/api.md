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

## Messages

The same messages go over the service socket and through ffi. Each operation is named
`section.verb` and has its own message (`clip.send` is `ClipSend`, its answer
`ClipSendResult`).

- **`Request`** `{api, id, op}`: `api` is the client's API version (`cbb_api::API`, now 1);
  `id` comes back in the response; `op` is one operation.
- **`Response`** `{id, result}`: the operation's result, `Done` for an operation that returns
  nothing but success, or `Error`.
- **`Event`**: a copy arrived (`clip_arrived`), this device's standing changed, the group
  changed, a notice, the main device changed, the group halted, a join request, a process
  state, and in debug mode the engine's log and its bugs.

Field numbers of `Request.op` and `Response.result` are grouped by section:

| Numbers | Section | File |
|---|---|---|
| 1–19 | engine: hello, status, events, settings | `engine.proto` |
| 20–39 | clipboard | `clip.proto` |
| 40–59 | devices | `devices.proto` |
| 60–89 | group, members' rights, admins | `group.proto` |
| 90–99 | commands to devices, quick actions | `commands.proto` |
| 100–109 | away from home | `away.proto` |
| 110–119 | processes: pairing, joining, invitations, a new group, a new main device | `process.proto` |
| 120–129 | the computer's own functions: remote paste, keyboard, TV remotes | `computer.proto` |
| 200–299 | host: what the app's platform code does for the engine; screens never call it | `host.proto` |

A process (pairing, joining, an invitation, creating a group, changing the main device) is
opened with `process.open`, moves through `ProcessState` states sent as the event `process`,
takes the person's answers with `process.answer`, and ends `done`, `failed` or `closed`. An
engine without an event stream answers `process.next`.

## Errors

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

`engine.hello` returns the error mode in effect (`ErrorMode`): in **debug** the app shows
`code`, `kind` and `details` under the message and logs every error it shows; in **release** it
shows the message only and logs the rest. An error of kind `BUG` is never hidden behind a
general text: release mode offers its details and a bug report.

## Secrets

A field that may carry a secret, such as a secret copy's text, a key, a PIN or a recovery
sheet, is marked with the option `[(secret) = true]` (`common.proto`). Nothing may log or show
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

A changed vector is a changed contract: a field's number or type changed, which breaks the apps
that use it.
