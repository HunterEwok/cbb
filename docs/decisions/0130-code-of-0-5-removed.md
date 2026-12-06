<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-130: Code of 0.5 removed from every part

- Status: accepted
- Decided: the owner, 2026-11-20

## Decision

The code of 0.5 goes from every part (the owner, 2026-11-20): since groups are 0.6 only
([D-126](0126-groups-0-6-only-on-phones.md)), what only a group made before 0.6 used is removed,
not kept beside the code of 0.6, in the core too: the records of version 2 and what signs them
(making a group and admitting into it with a group CA, the root's settings, the handover and the
takeover by a claim, the admin's renewals and orders on those records).

## Consequences

Their tests go with them; what 0.6 does instead is tested where 0.6 does it.
