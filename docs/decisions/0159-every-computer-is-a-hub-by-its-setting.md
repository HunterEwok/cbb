<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-159: Every computer is a hub by its own setting

- Status: accepted
- Decided: the owner, 2026-12-08

## Decision

Any member that can be a hub (a computer, a router or a board, not frozen) is one while its
**Hub** setting and sync over the internet are on, with no command and no naming by the main
device (the owner, 2026-12-08). The setting is on from the join. **Stop being a hub**, on the
device or from another one, turns it off, and nobody goes through the device until **Make it a
hub** turns it on again. The root's hubs record only orders the hubs, and the limit of 16 hubs
goes: the group's 256 devices bound them ([protocol](https://github.com/HunterEwok/cbb/blob/v0.6.3/docs/protocol.md), section 11, "Several
hubs").

## Consequences

`State::may_be_hub` asks only for the cap `hub` and no freeze; the hub order puts the root's
own device, then the admins, then the other members after the hubs record. The hubs credential
pads up to 256 server keys, which the forwarder and the relay of an older build refuse past 16:
the servers update with this build. A device made a hub picks the project's forwarder; one
that serves elsewhere is made a hub with a hub command, as before. The setting **Can be made a
hub** and its consent to turn sync over the internet on for a hub command go: only the device's
own user turns sync over the internet on.

## Ruled out

Root-named hubs with an automatic naming step; a limit of 16 hubs with a notice for the 17th;
a separate flag that remembers a stopped hub beside the setting.
