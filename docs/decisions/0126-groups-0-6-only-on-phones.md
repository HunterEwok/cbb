<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-126: Groups are 0.6 only on phones

- Status: partly replaced by [D-161](0161-first-start-erases-a-group-of-0-6.md)
- Decided: owner, 2026-11-20

## Decision

Groups are 0.6 only on the phones too (owner, 2026-11-20: no user of 0.5 exists): the phones' apps
run no member of a group made before 0.6.

## Consequences

`cbb_member_start` answers a folder without the group's `group.cbor` with "this group was made
before 0.6, which this version no longer runs: make a new group", and each app shows that its group
is from before 0.6 and offers to leave it or make a new group; the old folder is deleted only when
the person chooses Leave, never by the app itself. The core library and the kits keep no wire,
group file, certificates, commands, pairing or server credentials of 0.5 of their own
(architecture, 2026-11-21).
