<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-29: Certificates checked against group CA start

- Status: accepted

## Decision

Certificates are checked with the local clock, but never earlier than the group CA's start: a clock
that is behind does not break the group, an expired certificate is still rejected.
