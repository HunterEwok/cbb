<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-62: Separate control and admin sockets

- Status: accepted

## Decision

The control socket takes only the clipboard and the status; what changes the group (pairing,
removing, renaming, admins, takeover, freeze, sync away from home, the holder setting) takes the
admin socket, which only root or an administrator reaches, so membership in the `cbb` group no
longer gives a program the group's keys to use.
