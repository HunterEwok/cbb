<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-12: Own mDNS responder on Linux

- Status: accepted

## Decision

Own mDNS responder on Linux: no Go library publishes a separate name with its own lifetime, answers
per interface and sends goodbyes.
