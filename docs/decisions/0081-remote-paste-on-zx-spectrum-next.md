<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-81: Remote paste on ZX Spectrum Next

- Status: accepted

## Decision

On the ZX Spectrum Next remote paste is on after `.cbb install`, Enter too, unlike every other
device ([D-59](0059-remote-paste-is-opt-in.md), [D-71](0071-quick-actions-on-device-itself.md)):
the Next holds no secrets, its installer is run by its own user, BASIC's lines need Enter, and the
install says so and how to turn it off (`.cbb paste-receive off`, or any admin in the app).
