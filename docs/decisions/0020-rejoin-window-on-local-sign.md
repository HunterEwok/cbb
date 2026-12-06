<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-20: Rejoin window on local sign

- Status: replaced by [D-85](0085-one-clipboard-rule-and-live-window.md)

## Decision

The rejoin window opens only on a local sign that the member itself was away (start, wake), not
when it merely lost its peers.

## Consequences

A network that drops without a sleep is not noticed yet.
