<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-25: Hybrid clock mark ahead

- Status: accepted

## Decision

The hybrid clock saves a mark 10 seconds ahead before passing the last one, so it never goes back
after a crash.
