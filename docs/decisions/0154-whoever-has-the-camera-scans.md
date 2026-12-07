<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-154: Whoever has the camera scans

- Status: accepted
- Decided: the owner, 2026-12-06

## Decision

Whoever has the camera scans when a device joins at home, and the admitting device when both have
one (the owner, 2026-12-06); the joiner still dials
([D-119](0119-new-device-dials-admin-at-home.md)). A device with a screen and no group shows its own
code, `cbb://joiner?` with a secret of 32 random bytes, the key hash of its member key and its name:
`cbb pair` with no code draws it in the terminal, the Mac and tray apps' and a phone's Join show it.
A phone of the group scans it on Add a device, asks "Add <name>?" and opens a window whose ID and
CPace secret come from the code's secret and which takes only that key, so whoever only saw the code
cannot join first; the joiner finds that window by mDNS (a phone app browsing itself hands it to the
engine) and dials it. Show digits on the phone opens the usual window for a device that shows no
code, a phone joins a computer's window by scanning its QR code, and a computer joins another
computer by its digits or its window's link, pasted in the app as on the command line. `cbb://`
links open in the iPhone and Mac apps.

## Ruled out

Ruled out: a joiner that listens for the admitting device to dial it, which would turn
[D-119](0119-new-device-dials-admin-at-home.md) around, and a code that carries the joiner's
addresses, which a window's mDNS already gives.
