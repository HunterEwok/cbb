<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-134: Hub is never a phone

- Status: accepted
- Decided: the owner, 2026-11-23

## Context

A hub must stay on to be useful, and a phone sleeps and roams.

## Decision

A hub is a computer, a router or a board, never a phone (the owner, 2026-11-23): only a device of
the role `member` that is not frozen may be a hub, whether it holds an admin key, is the root's own
device or the hubs record names it; phones, watches and leaves are none, so the apps offer no "This
phone as the hub" and a phone's member serves no tunnel. An admin phone still makes a computer a
hub and freezes a device, as the computers' apps do.

## Consequences

Replaces [D-64](0064-phone-as-hub-while-app-open.md).
