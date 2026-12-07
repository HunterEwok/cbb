<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-37: Windows service and clipboard agent

- Status: accepted

## Decision

Windows runs the service as a Windows service plus a clipboard agent in each session, as on the
Mac, since a service cannot reach a session's clipboard; the control socket stays an AF_UNIX
socket, guarded by the access list of its directory, so the protocol and the client code are the
same everywhere.
