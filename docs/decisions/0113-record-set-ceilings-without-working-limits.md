<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-113: Record set ceilings without working limits

- Status: accepted

## Decision

A set of records has only the format's ceilings; the group's settings carry no working limit (this
part of [D-104](0104-record-set-ceilings-and-working-limits.md) is replaced). A claim to take the
group over pays for the little space its new root may use before the claim counts, and that space
goes when the claim goes; a root has a root's space once its takeover counts.

## Consequences

So a signer that was removed holds no more than its own key's ceiling, whatever it signs.
