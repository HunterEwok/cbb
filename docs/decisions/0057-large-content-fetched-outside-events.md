<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-57: Large content fetched outside events

- Status: accepted

## Decision

Large content travels outside the event: the event carries a manifest with SHA-256 hashes, the
bytes are fetched in chunks at lower priority than events from any member that has them, and the
clipboard is written only when everything has arrived and matches; each device sets its own limit
(100 MiB at home, 25 MiB away from home by default, at most 1 GiB), and the receiver's limit
decides.
