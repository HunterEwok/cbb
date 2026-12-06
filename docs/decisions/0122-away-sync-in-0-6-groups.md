<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-122: Away sync only in 0.6 groups

- Status: accepted
- Decided: the owner, 2026-11-20

## Decision

Sync away from home runs only in a group of 0.6: the service of a group made before 0.6 starts no
tunnel, hub, relay meeting or invitation from afar, and refuses each with why (`cbb global`, hub
and away-off commands, `cbb invite`, `cbb pair -invite` with an invitation of such a group); there
are no users of 0.5 (the owner, 2026-11-20). On 0.6 a hub's offer comes only from that hub, so a
member that never met the hub a hub moved to learns its offer when it meets it: the hub that moves
keeps serving the clients through its tunnel until the new hub serves, and then up to 5 minutes,
while they meet the new hub at home or at the group's relay, where `tunnel` goes as on any
connection, and only then sends them `moved`; a client away with neither home nor a relay loses the
hub until it meets the new one (architecture, 2026-11-21, option C; no new wire, W19/W20
unchanged). A hub that only passes copies on (`cbb global hub -forward-only`) is made on 0.6 by the
group's root alone, which signs its rights and names it in the hubs record; an admin's order for
one is refused as not done yet (architecture, 2026-11-21).

## Consequences

Its tests move to the records of 0.6 with the same assertions. The phones' member of 0.5
(`member/src/phone.rs`, the guest tunnel of a 0.5 invitation) keeps its away code until the phones
move to the records of 0.6 (architecture, 2026-11-21).
