<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-84: End-to-end sealed copies

- Status: accepted

## Decision

Copies are sealed end to end: the device that copies seals each copy, text, images and files, to
every device of the group that reads copies (X-Wing for each, ChaCha20-Poly1305 for the copy) and
signs it with its member key, so the members that pass it on, a hub among them, can neither read,
change nor forge it; only what passing it on needs stays outside (sender, time, readers, size in
steps). A hub is either trusted (the root or an admin, under the key level) or only passes copies
on (`forward_only`, no copy sealed to it, no key level), so key levels concern the root and the
admins.

## Ruled out

Rules out keeping hop-by-hop encryption, in which every member in between read the copies.
