<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-129: Copy lifetimes set by the group

- Status: accepted
- Decided: the owner, 2026-11-22

## Decision

How long a copy lives is the group's, set by the root (or an admin) and carried by every copy (the
owner, 2026-11-22): the `copies` record holds two lifetimes, `ttl_ms` for an ordinary copy (1
minute to 1 hour, 5 minutes by default) and `secret_ttl_ms` for a secret (5 seconds to 1 minute, 60
seconds by default); every member stamps the one for its kind on each copy it makes as the copy's
own `ttl`, now plain milliseconds (5 seconds to 1 hour) instead of an index into a list, so the
whole group sends the same, and a reader judges a copy by its own `ttl`. Past it the copy is gone:
a device that always listens no longer writes it, and a phone's "Last received" line hides at once.
protocol.md section 10, "The copies setting".

## Ruled out

One lifetime for every member's freshness check was ruled out, since a copy then lived as long as
each reader thought; `cbb ttl` and two settings lines on the phones set them.
