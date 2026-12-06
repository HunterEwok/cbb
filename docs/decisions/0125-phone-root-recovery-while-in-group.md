<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-125: Phone root recovery while in group

- Status: accepted
- Decided: architecture, 2026-11-21

## Decision

On a group of 0.6 a phone changes the root with the recovery key only while it is in the group: the
sheet's QR code or text, or the secret a YubiKey opens (`cbb_piv`'s `open`), goes to manage's
`change_root`, which writes the new start as `cbb recovery` does on a computer (`writers::recover`,
who stays chosen on `change_preview` first) and makes that phone the root; a new phone joins
afterwards through the new root's window. The root phone seals the sheet's secret onto a YubiKey
through the core (`cbb_piv`'s `inspect` and `seal`), so that the apps keep no PIV code of their own
for it.

## Consequences

Restoring a group on a phone that is in no group yet, with only the sheet or the card, comes with
0.7 (architecture, 2026-11-21).
