<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-124: Watch device ID without wrist signing

- Status: replaced by [D-140](0140-watch-as-device-signing-on-wrist.md)
- Decided: architecture, 2026-11-21

## Decision

A watch's device ID comes from a member key nobody keeps: in a group of 0.6 the root's `device`
record for a watch (role `watch`, `rights` `read`, the watch's own key as its admin key, the powers
and commands of `AdminKind::Watch`) names a member key the phone makes for the record and drops at
once, never stored, logged or sent (`writers::add_watch`, the manage action `add_watch`), so that
no statement or copy is ever signed as the watch; no new rule and no change to the core
(architecture, 2026-11-21). In 0.6 nothing signs on the wrist (the owner, 2026-11-21): the core
signs records over a digest, which the watch's key refuses since its holder must see what it signs,
and the watch apps check bodies of 0.5; the member answers no watch actions and refuses an action
from the wrist, saying it comes with 0.7, and the apps offer none on a group of 0.6 and say so.

## Consequences

Signing on the watch (`sign_es256` through `sign_data`, watch apps that check CBOR) and the watch's
identity key, the throwaway one or its admin key (decided with the final format), come with 0.7,
and 0.7 decides again with them which powers and commands a watch's record grants: in 0.6 no app
calls `add_watch`, so no watch holds them (architecture, 2026-11-21).
