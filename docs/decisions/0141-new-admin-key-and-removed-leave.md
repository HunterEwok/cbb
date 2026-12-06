<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-141: New admin key and removed device leaves

- Status: accepted
- Decided: the owner, 2026-12-04

## Decision

A device whose admin key the root took back makes a new one at once, and a removed device leaves
the group by itself (the owner, 2026-12-04): a taken-back key is never an admin's again, so the
device forgets it and makes a new one, which it offers the root on its own connection with message
`admin-offer` (t 31, proof label `cbb admin offer v1` over the group, the device and the key, not
bound to a session so that a key that needs its person signs it once); the root keeps it as a
pairing's offer, forgets the old offer when it takes a key back, and "Make admin" works again
without a new pairing. A device the records no longer list deletes the group's keys and files and
is ready to join again, as after a leave; a phone's app does it after two reads in a row show it
removed. When the root makes a member computer with the cap `hub` a hub that the records do not let
serve, it names it in its hubs record first (`writers::name_hub`). A refusal by the group's rules
reaches the apps as `group/refused`, with the rule's words as its details, never as a pairing
failure.

## Consequences

Phones do it as [D-142](0142-phone-offers-admin-key-on-join.md) says; a watch's new admin key comes
in a later version, and until then the root adds the watch again.

## Ruled out

Ruled out: keeping the taken-back key's offer and failing at "Make admin", and leaving a removed
device with its keys until its person taps Leave.
