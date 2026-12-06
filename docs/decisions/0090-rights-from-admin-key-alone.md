<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-90: Rights come from admin key alone

- Status: accepted

## Decision

A device's role says only how it behaves on the network; its rights come from an admin key alone.
Any admin with `admit` admits a phone that offers no admin key as a plain member, as it admits a
computer; only the root makes a phone an admin and signs the `admins`, `clock` and `root` records.

## Ruled out

Ruled out: the earlier rule that only the root signs a phone's device record, which kept an admin
from adding a phone without an admin key, such as a TV or the Aurora app, when the root phone was
away.
