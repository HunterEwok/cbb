<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-27: Engine remembers secrets for 12 hours

- Status: accepted

## Decision

The engine remembers secrets for 12 hours; a watcher offering one again without its mark makes no
event, a deliberate action makes it a secret again.
