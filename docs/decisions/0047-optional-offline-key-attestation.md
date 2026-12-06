<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-47: Optional offline key attestation

- Status: accepted

## Decision

Key attestation (TPM, Android) is built as an option, off by default and not used in the project's
own setup; it is checked only offline, so no maker's or Apple's server is involved.

## Consequences

(Refined by [D-70](0070-offline-and-strict-key-attestation.md).)
