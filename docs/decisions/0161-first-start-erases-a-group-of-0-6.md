<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-161: The first start erases a group of 0.6

- Status: accepted
- Decided: the owner, 2026-12-22

## Decision

The first start of 0.7 erases the group of 0.6 it finds, its keys too, without reading it and
without a question. The device's settings stay. People make their groups anew.

## Consequences

No part of CBB reads the files of 0.6. The engine knows them by name alone (`engine/src/erase.rs`):
the two files that mark such a group go last, so that an erasing cut short goes on at the next
start. Each app erases the keys it made for that group, and no app has a screen about an old group.
The removed keys are of no use to anyone: the records of 0.6 mean nothing on the bus.

## Ruled out

A question before erasing; moving a group of 0.6 to the bus.
