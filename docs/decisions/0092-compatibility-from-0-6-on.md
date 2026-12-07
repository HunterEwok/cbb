<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-92: Compatibility from 0.6 on

- Status: partly replaced by [D-131](0131-preliminary-0-6-format-and-promises.md)

## Decision

Compatibility from 0.6 on: a device of one release works in a group with devices of the release
before it (0.7 with 0.6, 0.8 with 0.7), and an update never breaks a group or makes it be set up
again. New record types and fields come only with a new `v`, which older devices keep, pass on and
answer with a request to update (protocol.md, section 10, "The state"); CI updates members of the
last release to the new build and checks the group survives.

## Ruled out

Ruled out: no promise before 1.0.0, which 0.5 had; 0.5 groups are still set up again on 0.6.
