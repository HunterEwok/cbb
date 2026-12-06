<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-121: Pinned forwarders, server faces and relays

- Status: accepted
- Decided: architecture, 2026-11-21

## Decision

The root signs which key a hub takes at each forwarder: field 11 of the `hub` command's orders
lists each forwarder as its address with its pin, so no hub trusts a forwarder's key on first use.
Field 10 names the hub by its address away from home and the hash of its member key, not a
WireGuard key, which each device derives toward a hub from its own secret: a receiver whose key it
does not name refuses the command (architecture, 2026-11-21).

A `credentials` message (t 11) always names the server its credentials are for by its pin (field 4,
refused when absent) and its address (field 5): the group shows each server a face of its own
(A-55), a tag, period key, versions and server keys that no other server sees, and never one face
for all, so servers cannot link a group's visits (the owner, 2026-11-20). The root makes a face for
each server it knows the group uses: the project's relay, forwarder and push service by the newest
keys.json, else the pins built in (push has none built in), the group's own relays from its
settings, and the forwarders of its hubs: those its `hub` commands named in field 11 and its own
hub's, kept in `hub-forwarders.json` while the records allow that hub; a hub registers there with
the hubs' credential of that face, which lists the group's hubs in their order, those of the root's
`hubs` record and then the admins, so that an admin phone, which no `hubs` record names, registers
too; a phone takes the root's `hub` command only as its forwarder setting and never turns its hub
on or off by it (architecture, 2026-11-21).

The user's own relay is a group setting the root signs, not a setting of each device: field 15 of
`settings`, `servers`, reshaped in the draft to at most 16 `[kind, endpoint, pin]`, each kind and
endpoint once; 0.6 writes relays (kind 2) alone, set by `cbb global relay` on the root alone (an
admin asking the root comes with a command of its own in 0.7; the owner, 2026-11-21), and a reader
passes over a kind it does not know (the owner, 2026-11-20, "group setting"). A group meets at a
relay only when the root chose one, with consent: `cbb global relay default` writes an entry for
the project's relay, its name with its key's pin, `cbb global relay off` removes them all, and no
relay entries never mean the project's relay (architecture, 2026-11-21).
