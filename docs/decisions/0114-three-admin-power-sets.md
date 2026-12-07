<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-114: Three sets of admin powers

- Status: accepted

## Decision

An admin's powers and the commands it may sign stay separate in its record, but nobody picks them
one by one: the core holds three sets, for a watch, a computer and a phone, and the apps write the
set of the device's kind. A computer's set never takes the group over, whatever the root is, since
a computer with its key in a file would then take a group of phones; a group without a phone is
taken over with its recovery key.
