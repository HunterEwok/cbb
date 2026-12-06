<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-117: Root change by recovery key only

- Status: accepted

## Context

This follows from the record types 5, 11 and 12 being retired.

## Decision

On the records of 0.6 the group's root changes only with its recovery key (rule 33):
`cbb takeover`, `cbb takeover -delay` and `cbb handover` (the control operations `take_over`,
`takeover_delay` and `hand_over`) answer an explicit error that points to `cbb recovery`, never a
"not yet": an admin no longer takes the group over by itself, and no claim waits.
