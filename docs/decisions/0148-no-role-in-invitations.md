<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-148: No role in invitations

- Status: partly replaced by [D-151](0151-best-key-store-and-no-file-key-admins.md)
- Decided: the owner, 2026-12-05

## Decision

The device's kind leaves invitations and the core derives what it can from keys and build facts (the
owner, 2026-12-05): an invitation and a home window name no role, and every device joins as a plain
member with the rights a window gives (read, send, secrets, and hub for a device with the cap
`hub`); a light device (role `leaf`) joins at any window with no rights and never holds an admin
key; nobody is admitted as an admin as they join, so **Admit it as an admin**, `cbb pair -admin`,
`cbb invite -phone`, `AddDevice.admin` and `Invite.phone` are gone. Every device but a light one
offers its admin key as it joins, and the root makes it an admin later where its store is one the
group accepts (attested, or its word for hardware per `key_level`; a key in a file only with
`cbb admin -allow-file-key`, whose warning says that such an admin can remove the other admins);
there is no `admin` cap to declare (bit 1 is read from 0.6.3 and grants nothing).

Every admin gets one set, whatever kind of device it is and whatever keeps its key, a TPM or a
Mac's Secure Enclave that signs unattended included (`records::body::admin_grants`: admit, manage,
remove, remove admins, freeze, thaw, hubs, all commands): the person who makes a device an admin
accepts that whoever holds it acts as one; any admin freezes, thaws and removes any other admin,
and nobody the root. The cap `hub` is a fact of the build, "runs as an always-on service": the
project's `cbb` service sets it on computers, Raspberry Pis (the ZX Spectrum Next's too) and
routers; the phone, tablet and watch apps and the sandboxed desktop builds (the Mac App Store,
Flatpak, Snap) never do, and phones stay never hubs ([D-134](0134-hub-is-never-a-phone.md)); a
build that claims it falsely only lets the root choose it. A watch is added by the root or an admin
with the rights any device gets.

## Consequences

Replaces [D-60](0060-freezing-and-removing-admins.md); amends
[D-89](0089-one-member-role-with-capabilities.md) (no `admin` cap),
[D-140](0140-watch-as-device-signing-on-wrist.md) (a watch's rights) and
[D-142](0142-phone-offers-admin-key-on-join.md) (no admission as an admin).

## Ruled out

Ruled out: a role in the invitation, admin sets that follow how a key is protected, and declaring
that a device may be an admin.
