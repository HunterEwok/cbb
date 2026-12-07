<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-150: Hubs known with sync over the internet off

- Status: accepted
- Decided: the owner, 2026-12-06

## Decision

A device knows its hubs whether or not sync away from home is on there, and **Everywhere** decides
only whether it goes through them (the owner, 2026-12-06): turned off again after the user's
consent, sync away from home keeps its tunnel keys and the hubs' offers (`paused` in `tunnel.json`),
goes on sending `tunnel` to the hubs it meets and keeping their offers, but dials no hub and reports
itself off; turned on again it reaches its hub at once, even one made a hub meanwhile. A hub sends
`hubs` (t 16) to the devices that may not be hubs too, serving while it is a hub and stopped when it
stops (not when it moves), so their device lists show it as it last said, and a device that hears
stopped forgets its offer. Every device makes its tunnel keys as it starts, with sync away from home
off, so that it knows its hubs from the first time it meets them at home, and the hubs take its key
then; the person accepts that whoever copies a device whose keys sit in files may reach its hub from
the internet until the device is removed, with or without the switch, and the consent for sync away
from home still says so (the owner, 2026-12-06).

## Ruled out

Ruled out: keys made only once the person turned sync away from home on, which left a new device
without its hubs; forgetting the keys when turned off, which hid a hub made meanwhile until the
device met it at home with the switch on, and a device's list taking a hub from the offers it holds
alone, which kept a stopped hub shown as one.
