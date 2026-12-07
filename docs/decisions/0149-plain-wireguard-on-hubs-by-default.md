<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-149: Plain WireGuard on hubs by default

- Status: accepted
- Decided: the owner, 2026-12-06

## Decision

A hub serves plain WireGuard unless its user or the root turns AmneziaWG or VLESS on (the owner,
2026-12-06): `cbb global hub -obfuscate` and `-vless` (the API's `obfuscate_on` and `vless_on`) turn
them on, VLESS bringing AmneziaWG with it, `-no-obfuscate` and `-no-vless` off; a hub made again
with neither keeps what it had, so "Make hub" on another device never turns them on or off. The way
over VLESS checks the site's certificate with the system's trust (`rustls-platform-verifier` on
Apple systems and Windows, the system's files and Android's folders elsewhere), and a way over VLESS
that does not start leaves the hub's addresses over UDP to be tried.

## Ruled out

Ruled out: AmneziaWG on every hub by default, which made networks that let WireGuard through pay for
what only strict networks need.
