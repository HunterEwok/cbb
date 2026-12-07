<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-14: Hybrid clock and event age

- Status: accepted

## Decision

The hybrid clock never refuses a timestamp and warns about skew measured per connection; events
carry their age for the 45-second rule and secret expiry, and local durations count sleep.
