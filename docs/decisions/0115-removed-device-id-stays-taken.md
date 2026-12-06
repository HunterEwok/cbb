<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-115: Removed device ID stays taken

- Status: accepted

## Decision

The ID of a removed device stays taken: the device comes back only through a new admission, with a
new key and so a new ID. The kind of a device, small or not, is fixed by the root's first record of
it and no later record changes it.
