<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-152: Everything on when a device joins

- Status: accepted
- Decided: the owner, 2026-12-06

## Decision

Everything is on when a device joins (the owner, 2026-12-06): every device of a group is its
owner's, so a computer or small device that joins turns on remote paste with Enter and the text
consoles, every quick action, reboot and shut down included, and being made a hub, and every device
that joins, phones and watches too, starts with sync over the internet on; a device whose own keys
are in a file is no exception. The device's user turns each off in its Settings or with `cbb`, and
any admin still turns them off from afar, but never on
([D-71](0071-quick-actions-on-device-itself.md)). The apps say so once, before the code or the
digits, with Don't show again; the session of the user who ran `cbb pair` allows Enter as that user,
and the Linux installer writes the polkit rule for every preset, since the service runs only the
actions that are on. Only a join writes these settings: an update changes nothing on a device
already in a group, and leaving still turns remote paste and the quick actions off
([D-83](0083-device-leaves-group-by-itself.md)). The system's own permissions (Accessibility on a
Mac, input on Linux and Windows, notifications on the phones) stay the system's question.

## Consequences

Partly replaces [D-59](0059-remote-paste-is-opt-in.md),
[D-71](0071-quick-actions-on-device-itself.md) and [D-82](0082-sync-away-from-home-consent.md).

## Ruled out

Ruled out: asking for each right at the join, which a person who owns every device answers yes to
anyway, and turning them on by an update, which would widen devices in a group without a word.
