<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-140: Watch as device signing on the wrist

- Status: partly replaced by [D-160](0160-the-core-stands-on-the-bus.md)
- Decided: the owner, 2026-12-04

## Decision

A watch is a device of the group like a phone, made an admin by a button like any other, and signs
on the wrist (the owner, 2026-12-04, replacing
[D-124](0124-watch-device-id-without-wrist-signing.md)): the root's phone adds it as no admin
(`writers::add_watch`, role `watch`, `rights` `read`, `store` hardware), keeps the key the watch
made in its Secure Enclave as the watch's offer (`cbb_member::offered`), and "Make admin" names
that key with a phone's powers and commands (`AdminKind::Phone`; `AdminKind::Watch` is gone), since
a watch's key, like a phone's, needs its person; a watch is never a hub
([D-134](0134-hub-is-never-a-phone.md)). The watch's key signs the whole message of a record or a
command, never a digest: the core signs through `ExternalKey::sign_data` and checks what comes back
(`identity::sign_external`), the watch reads the message through the core before it signs
(which refuses anything but a record's or a command's message), and the phone
carries it over its link: the API's process `watch_sign` (state `need_signature`, answer
`signature`) or `cbb_member_manage_watch`.

## Consequences

The watch's device ID still comes from a member key nobody keeps, so nothing signs a statement or a
copy as the watch until the watch runs a member of its own; the core builds for watchOS without the
tunnel. A watch as the group's root, a group made on the watch and the watch's own way to the group
(watchOS gives an app no sockets, TN3135) come after a prototype.

## Ruled out

Ruled out: a watch whose actions the phone signs with its own key, which needs the phone's app open
for Face ID, and keeping a smaller set of powers for watches.
