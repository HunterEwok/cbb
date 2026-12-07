<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-82: Consent once for sync away from home

- Status: partly replaced by [D-152](0152-everything-on-when-a-device-joins.md)

## Decision

Sync away from home is consented to once on each device by its own user, at install, at pairing or
in the app, and stays off without that consent; with it the device turns sync away from home on by
itself once it is in a group, and the root or an admin may turn it on again there with a signed
command or make the device a hub, so no one types a command on each computer. A device that is
never a hub or an admin (keys in a file, rootless, a lite member) still goes online at once with
the consent and keeps its role.

## Consequences

On Linux and Windows the installer and `cbb pair`, which run with root, write the group's servers
into the system's limit right away; nothing runs as root for it later, and a server that changes
asks for `sudo cbb global allow`. The limits stay: a device whose keys sit in a file consents only
after the warning of [D-45](0045-sync-away-from-home-by-user.md), the key level decides who may be
an admin or a hub ([D-66](0066-group-key-level.md)), a rootless install is never a hub
([D-79](0079-rootless-linux-install.md)), and a watch still signs only the commands that turn
things off. It replaces [D-45](0045-sync-away-from-home-by-user.md)'s turning on "by the user ...
on each device"; ruled out: turning it on by default without asking, which would widen every device
the moment it joins.
