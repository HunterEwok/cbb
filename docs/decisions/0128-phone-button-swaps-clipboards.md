<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-128: Phone button swaps clipboards

- Status: accepted
- Decided: the owner, 2026-11-22

## Decision

A phone's one button swaps instead of picking a direction, and the live window no longer limits
writes (the owner, 2026-11-22): a device that always listens keeps its own clipboard equal to the
group's buffer, writing whatever becomes the group's current copy however old (a copy made before
the current one never becomes current), while on a phone, which listens only sometimes, the gesture
always swaps the phone's own clipboard and the group's buffer, with no time rule, an empty phone
clipboard only taking the group's text; opening the app (a start or a return from the background,
not from the system's own windows) swaps nothing but makes the phone a device that always listens
while the app is on screen: a phone clipboard changed since the app last saw it goes to the group,
and otherwise the phone takes the group's buffer. Secrets swap like any text with their mark, and
what the app wrote itself is no new copy. design.md, "The one button".

## Ruled out

Guessing which side is newer was ruled out: the person does not see the copy times.
