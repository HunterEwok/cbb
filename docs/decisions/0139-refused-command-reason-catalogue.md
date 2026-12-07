<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-139: Refused command reason catalogue

- Status: accepted
- Decided: the owner, 2026-12-04

## Decision

A refused command says why with a word of one catalogue, and the person sees what to do (the owner,
2026-12-04): `result` carries an optional `why` (field 7) from `core/src/wire.rs`; every app and
`cbb` show their own text for the word, naming the device and the setting to turn on, and the
device's reason goes to the log and the error details only. On the refusing computer, a refusal its
user can lift is a notice for an hour with Allow, and a system notification once; other refusals
and routine work notify nobody. A computer's user may let the group's admins make it a hub while
sync away from home is off there (`cbb global hub allow`, **Can be made a hub**), which the command
then turns on; off by default, so no admin turns a computer's traffic outward without its user's
word.

## Ruled out

Ruled out: showing the device's raw text, which named internal states, and an admin turning sync
away from home on remotely without the computer's consent.
