<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-147: Project servers in build settings only

- Status: accepted
- Decided: the owner, 2026-12-05

## Decision

Nothing in the code names the project's servers but the build's settings (the owner, 2026-12-05): a
person who runs CBB without the project's servers builds every part, the apps under their own Apple
and Google accounts with their own push keys, their own push service, forwarder and relay, and
their own release key for `keys.json`, and that is a separate installation: the project's servers
take nothing of theirs and theirs nothing of the project's. The addresses and pins of the project's
relay, forwarder and push service, and the release key that signs `keys.json`, become build
settings whose defaults are the project's; a group's own relays
([D-121](0121-pinned-forwarders-server-faces-and-relays.md)) and its hubs' forwarders stay in its
records, and a watch uses whatever forwarder its group's records name
([D-146](0146-watch-reaches-group-over-https.md)).

## Consequences

How to build such an installation is written in the docs.

## Ruled out

Ruled out: the project's servers accepting another installation's push keys or forwarders, and
addresses a person types in an app.
