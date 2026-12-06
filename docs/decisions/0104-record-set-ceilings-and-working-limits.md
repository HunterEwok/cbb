<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-104: Record set ceilings and working limits

- Status: partly replaced by [D-113](0113-record-set-ceilings-without-working-limits.md)

## Decision

The format fixes only ceilings for a set of records (1024 of a root key, 256 of an admin key, 4096
records and 2 MiB in all); the working limits are in the group's settings, signed by the root. What
a member keeps is a function of the set, not of the order of arrival, and no rule of the records
reads a clock.
