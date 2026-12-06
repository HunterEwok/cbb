<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-127: YubiKey recovery key slot rules

- Status: accepted
- Decided: owner, 2026-11-21

## Decision

The recovery key on a YubiKey (0.6) never changes the card's management key and never overwrites a
slot (owner, 2026-11-21): a PIN-protected key is used quietly after the PIN, the factory key as it
is, any other key typed; nothing resets PIV. The key goes in the first retired slot from 95 down to
82 with neither a key nor a certificate, so a card with other uses (keys in 82 and 83) and several
groups each keep their own slots, and the sealed secret travels in that slot's own certificate
object, as a certificate whose CN `cbb recovery <tag>` names the group and whose private extension
carries the bytes, signed by a throwaway key nobody checks; a device finds the group's slot without
the PIN.

## Consequences

The object 5FC121 and replacing a factory key by consent are gone (`recovery::inspect`,
`replace_default`): asking the person about the management key confused more than it protected,
since anyone holding the card could only spoil the copy, never read it, and the sheet backs it.
docs/protocol.md, section 9, "The recovery key on a YubiKey (0.6)"; `member/src/piv/recovery.rs`.
