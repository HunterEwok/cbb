<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-18: Secrets restricted by control socket

- Status: accepted

## Decision

Secrets reach only root and the `cbb` group; the control socket enforces it through file
permissions.
