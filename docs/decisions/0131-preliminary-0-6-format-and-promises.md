<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-131: Preliminary 0.6 format and promises

- Status: accepted
- Decided: the owner, 2026-11-20

## Decision

0.6 makes the promises 0.5 made (the owner, 2026-11-20): none that devices of different releases
work in one group, and its format and protocol are preliminary.

## Consequences

The promise of one release back ([D-92](0092-compatibility-from-0-6-on.md)) and the format's freeze
([D-100](0100-strict-cbor-for-messages-and-records.md)) start with 0.7, whose format and protocol are
final, so that 0.6 ships on the core the simulator, the fuzzers and TLC checked instead of waiting
for the last changes to it.
