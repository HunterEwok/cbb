<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-156: Watch passcode for each action

- Status: accepted
- Decided: the owner, 2026-12-06

## Decision

The watch confirms an action near its iPhone, with the iPhone's key or its own, by its passcode,
asked for each action as Face ID is on the iPhone (the owner, 2026-12-06): a watch unlocked on the
wrist alone confirms nothing. One check counts for 30 seconds, as Face ID on the iPhone and a computer's
confirmation of an everyday change do, so that steps one right after another ask once (the owner,
2026-12-07). The phone's Add Apple Watch also turns on Approve with Apple Watch in
one step.

## Consequences

Partly replaces [D-145](0145-apple-watch-confirms-root-signing.md) (the wrist alone confirmed).

## Ruled out

Ruled out: the wrist alone as the confirmation, which let whoever wears an unlocked watch act as the
group's root.
