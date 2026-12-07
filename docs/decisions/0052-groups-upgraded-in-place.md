<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-52: Groups upgraded in place

- Status: accepted

## Decision

Groups made before [D-51](0051-admin-cas-in-computer-created-groups.md) are upgraded in place with
a `root` record signed by the old group CA key and a revocation of that key; a leftover copy of the
old key can break such a group but never take it over.
