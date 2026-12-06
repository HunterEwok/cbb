<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-135: Apps use the app API only

- Status: accepted
- Decided: the owner, 2026-11-28

## Decision

The apps reach their group only through the app API (the owner, 2026-11-28 and 2026-11-29;
docs/api.md): one API, its messages in Protobuf (`api/proto`) with the generated code committed,
answered by the engine inside the app on phones and watches and by the service on computers.

## Consequences

The apps' own bindings to the core are removed, not kept beside it: the kits' Core, CoreMember,
CorePairing, GroupState and PhoneGroup, and the Mac's JSON control client. Their tests go with
them; what the engine does is tested in the engine (`ffi/src/engine`, `member/src/api`, the core),
and the apps test what is still theirs: what they read of the API's messages, and their hosts'
keys, cards and files.
