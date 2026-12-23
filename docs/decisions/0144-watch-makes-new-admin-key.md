<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-144: Watch makes new admin key again

- Status: partly replaced by [D-160](0160-the-core-stands-on-the-bus.md)
- Decided: the owner, 2026-12-05

## Decision

A watch whose admin key the root took back makes a new one when the root makes it an admin again
(the owner, 2026-12-05): "Make admin" shows for a watch with no offer on the root, whose phone asks
the watch over their link for a new Secure Enclave key under the watch's own device ID, keeps it as
the watch's offer (the API's `devices.add_watch` with `watch`, the member's `keep_watch_key`, with
an `admin-offer`'s checks: a key new to the group, from a device that may be an admin and is none),
and then makes it an admin; nothing is signed for the offer, as nothing is when the root adds a
watch, since both trust the same link.

## Ruled out

Ruled out: an `admin-offer` proof signed on the wrist, which a phone that carries it could make
with a key of its own as well, and adding the watch again as a new device.
