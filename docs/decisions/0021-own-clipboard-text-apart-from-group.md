<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-21: Own clipboard text apart from group state

- Status: accepted

## Decision

Each member keeps its own clipboard text apart from the group state; `cbb paste`, tmux, the
console helper and the iPhone button use it.
