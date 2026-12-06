<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-34: Signed records for devices and revocations

- Status: accepted

## Decision

The devices list and revocations are signed records in a set that only grows and spreads through
the member protocol; what it says depends on the set alone, so the group converges.

## Consequences

Two admins that revoke each other both lose admin rights.
