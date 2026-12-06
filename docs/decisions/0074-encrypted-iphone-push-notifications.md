<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-74: Encrypted iPhone push notifications

- Status: accepted

## Decision

Prompt notifications on the iPhone may come through Apple's push, sent by a stateless sender at
`cbb.tools` with the content encrypted to the phone's key and opened only on the phone; Apple
learns that a push was sent and when, `cbb.tools` the push token, the hub's address and the time,
and the user agrees to that before it is used.
