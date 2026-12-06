<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-133: Apps termbase checked in CI

- Status: accepted
- Decided: the owner, 2026-11-23

## Decision

The apps' words follow a termbase checked in CI (the owner, 2026-11-23): `apps/l10n/terms.json`
gives each concept one word in each language and the words it does not use, and
`go run ./tools/strings -lint` fails on a string that strays from it, on a rule of Vale (run at a
pinned version through `go run`, so nothing is installed) and on one English text translated two
ways. The apps call the root the main device; root stays the protocol's and the documentation's
word. Russian takes the words the platforms use in place of the colloquial ones, and a YubiKey is
inserted over USB-C and held to the phone for NFC (Yubico Authenticator's and the phones' wording);
the termbase lists every word.

## Ruled out

Ruled out: a review by eye alone, which let colloquial words through, and a language model as the
check, whose verdicts do not repeat.
