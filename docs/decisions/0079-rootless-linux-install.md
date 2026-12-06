<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-79: Rootless Linux install

- Status: accepted

## Decision

A full member or a lite member on Linux may be installed without root (`rootless`), as the user's
own systemd service with its files in the user's home: it says so in its hello and its device
record, and it is never the root, an admin or a hub, not even after a warning, since every program
of the user can read its keys. The system install stays the default and the advice; on SteamOS it
is kept across updates under `/opt` rather than made rootless.
