<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-64: Phone as hub while app is open

- Status: replaced by [D-134](0134-hub-is-never-a-phone.md)

## Context

Everyone has a phone, not everyone a computer, so the phone does what it can until a better device
takes over.

## Decision

A group made on a phone has the phone as its hub while the app is open: at home it accepts member
connections, from afar it registers with the forwarder over an outgoing connection, and its clients
retry often; the app suggests once moving the hub to a computer that is always on, the old hub
passing its clients' keys to the new one, and the user may keep the phone as the hub.
