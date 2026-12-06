<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-101: Device and group IDs from keys

- Status: accepted

## Decision

A device's ID is the hash of its member key, and a group's the hash of its first root key. A
device's key never changes: a new key is a new device, admitted again, which may name the device it
replaces.

## Ruled out

This rules out a record that gives an existing device another key.
