<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-103: Conflicting takeover claims stop the group

- Status: accepted

## Decision

Two claims to take the group over that cannot both stand stop the whole group, as before, rather
than only the claims: a device that should not read copies must not go on reading them. Only the
root resolves it, and the root's own actions work during the stop.
