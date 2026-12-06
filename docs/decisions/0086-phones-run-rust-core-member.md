<!-- SPDX-License-Identifier: AGPL-3.0-only -->
# D-86: Phones run the Rust core member

- Status: accepted

## Decision

The iPhone and Android apps run the Rust core's member (ffi/, docs/core-api.md, "The member") in
place of their own Swift and Kotlin nodes: one implementation of the member protocol, the clipboard
rule and the button for every phone, as the Aurora app runs it.

## Consequences

The apps keep what is theirs: finding the members (Bonjour, NSD) and handing their addresses in,
the keys and Face ID or BiometricPrompt, pairing, the records they sign, the tunnel and the relay
(whose loopback ports they hand in), and the answers to commands, renewals and tunnel keys, which
the member asks of them by its events.
