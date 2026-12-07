<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-15: macOS LaunchDaemon and pasteboard LaunchAgent

- Status: accepted

## Decision

macOS runs the service as a LaunchDaemon plus a pasteboard LaunchAgent, which avoids the Local
Network prompt; installing needs administrator rights.
