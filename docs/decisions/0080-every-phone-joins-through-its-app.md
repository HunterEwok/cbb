<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-80: Every phone joins through its app

- Status: accepted

## Decision

Every phone joins through its app, with a key of its own: the way in for an iPhone without the app
(the shortcut, its tokens, the name-constrained iPhone CA and the shared address `cbb.local` with
its election) is removed now that the app has an Apple developer account, so the group has one kind
of trust and every key in it can be revoked by a record.
