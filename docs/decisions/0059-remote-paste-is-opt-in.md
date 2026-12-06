<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-59: Remote paste is opt-in on each device

- Status: accepted

## Decision

Remote paste is opt-in on each device, turned on by its own user; Enter and root consoles are off
by default and turned on separately; any admin turns remote paste off on any member with a signed
command, and the root or an admin phone removes a stolen admin with one action (refines
[D-54](0054-admin-remote-paste.md)).
